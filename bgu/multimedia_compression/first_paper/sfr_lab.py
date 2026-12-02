"""
sfr_lab.py  -  Slanted-edge MTF lab (completed version)

Steps 2-5 of sfr() (ESF, LSF, MTF) and mtf50() were completed by us. The function signatures are unchanged,
because experiments.py calls them.

Synthetic edge with a KNOWN MTF  ->  noise  ->  JPEG  ->  slanted-edge SFR  ->  compare with truth.
Requires: numpy, scipy, pillow, matplotlib
"""
import io                                  # in-memory file, used to save the JPEG without writing to disk
import numpy as np                         # arrays and math
from scipy.special import erf              # error function, used to build the blurred edge
from PIL import Image                      # Pillow, used for the JPEG encoder/decoder

# ----------------------------------------------------------------------------- 1. synthetic target
def render_edge(size=256, angle_deg=5.0, sigma=0.6, dark=51, light=204, offset=0.3, ss=8):
    """Near-vertical edge (dark left, light right) rotated by angle_deg from vertical.
    Optics = Gaussian PSF with std 'sigma' [px]  -> blurred edge is exactly a normal CDF.
    Sensor  = 100%-fill-factor square pixel      -> integrated by ss x ss supersampling.
    Returns a float image in DN (0..255), no noise, no quantisation."""
    t = np.deg2rad(angle_deg)                              # edge angle in radians
    sub = (np.arange(ss) + 0.5) / ss - 0.5                 # sub-pixel sample offsets
    y, x = np.mgrid[0:size, 0:size].astype(float)          # row (y) and column (x) of every pixel centre
    cx = size / 2 + offset                                 # x position of the edge in the middle row (small offset so it is not exactly on a pixel border)
    acc = np.zeros((size, size))                           # sum of the edge values over all sub-pixel samples
    for dy in sub:                                         # loop over ss x ss sample points inside each pixel
        for dx in sub:
            X, Y = x + dx, y + dy                          # position of this sample point
            d = (X - cx) * np.cos(t) - (Y - size / 2) * np.sin(t)   # signed distance to the edge line
            acc += 0.5 * (1 + erf(d / (np.sqrt(2) * sigma)))        # Gaussian-blurred edge = normal CDF of the distance (0 = dark, 1 = light)
    return dark + (light - dark) * acc / ss**2             # average over the pixel (100% fill factor) and scale to the dark/light DN levels

def true_mtf(f, sigma=0.6, angle_deg=0.0):
    """Ground truth along the edge normal: Gaussian optics x square-pixel aperture.
    A square pixel seen along a direction tilted by angle_deg has MTF sinc(f cos t) * sinc(f sin t).
    f in cycles/pixel."""
    t = np.deg2rad(angle_deg)                              # angle in radians
    # MTF of the Gaussian blur (exp term) times the MTF of the square pixel seen along the edge normal (two sinc terms)
    return np.exp(-2 * np.pi**2 * sigma**2 * f**2) * np.abs(np.sinc(f * np.cos(t)) * np.sinc(f * np.sin(t)))

def add_noise(img, sigma_n, seed=0):
    """Additive white Gaussian noise [DN] with a FIXED seed -> identical noise in every condition."""
    if sigma_n == 0:                                       # no noise requested: return an unchanged copy
        return img.copy()
    return img + np.random.default_rng(seed).normal(0, sigma_n, img.shape)   # add Gaussian noise with std sigma_n, same noise for the same seed

def to_uint8(img):
    return np.clip(np.round(img), 0, 255).astype(np.uint8)   # round to whole numbers, keep them in 0..255, store as 8-bit like a real image

def jpeg(img_u8, quality):
    """Grey-scale JPEG round trip with Pillow. Returns (decoded image, bits per pixel)."""
    buf = io.BytesIO()                                     # in-memory "file" for the compressed image
    Image.fromarray(img_u8, mode='L').save(buf, format='JPEG', quality=quality, subsampling=0)   # compress as grey-scale JPEG at quality Q
    bpp = 8 * buf.tell() / img_u8.size                     # file size in bits divided by the number of pixels = bits per pixel
    return np.asarray(Image.open(io.BytesIO(buf.getvalue())), dtype=float), bpp   # decode the JPEG back to a float image

# ----------------------------------------------------------------------------- 2. slanted-edge SFR
def edge_fit(img, win=8):
    """STEP 1: locate the edge in every row and fit a straight line x = a*y + b.
    Per row: derivative along x, find its peak, take the centroid within +-win px of the peak
    (a window keeps noise far from the edge out of the centroid)."""
    img = np.asarray(img, dtype=float)       # uint8 would wrap around in np.diff!
    dx = np.diff(img, axis=1)                # difference between neighbouring pixels in each row (horizontal derivative)
    dx = np.abs(np.apply_along_axis(lambda r: np.convolve(r, np.ones(3) / 3, 'same'), 1, dx))   # smooth each row with a 3-pixel average to reduce noise, keep the size
    xs = np.arange(dx.shape[1]) + 0.5        # x position of each derivative value (halfway between the two pixels)
    rows = np.arange(img.shape[0])           # row indices
    xc = np.empty(len(rows))                 # edge position found in each row
    for r in rows:
        p = np.argmax(dx[r]); lo, hi = max(p - win, 0), min(p + win + 1, dx.shape[1])   # strongest derivative in the row, and a window of +-win pixels around it
        w = dx[r, lo:hi]                     # derivative values inside the window, used as weights
        xc[r] = (w * xs[lo:hi]).sum() / w.sum()   # weighted centroid -> sub-pixel edge position in this row
    a, b = np.polyfit(rows, xc, 1)           # first straight-line fit x = a*y + b through all rows
    resid = xc - (a * rows + b)                              # reject outlier rows, refit once
    keep = np.abs(resid) < 3 * np.std(resid) + 1e-9          # keep rows within 3 std of the line (1e-9 avoids problems when std = 0)
    return np.polyfit(rows[keep], xc[keep], 1)               # final line fit using only the good rows

def sfr(img, oversample=4, half_width=24):
    """ Slanted-edge MTF (ISO 12233 style). Returns f [cy/px], MTF, dict of intermediates.
    oversample=4 constructs an ESF with quarter-pixel bins.
    half_width limits the analyzed distance to +/- half_width pixels."""
    img = np.asarray(img, dtype=float)        # work in float so differences can be negative
    a, b = edge_fit(img)                      # edge line: x = a*y + b   (given)
    H, W = img.shape                          # image height and width
    y, x = np.mgrid[0:H, 0:W].astype(float)   # row (y) and column (x) of every pixel centre

    # STEP 2 - ESF: build an oversampled Edge Spread Function
    # Measure the signed perpendicular distance from each pixel center to the
    # line x - a*y - b = 0; the denominator converts it to Euclidean distance
    d = (x - a * y - b) / np.sqrt(1 + a**2)

    # Define the bin width and centres
    bw = 1.0 / oversample
    n_bins = int(2 * half_width / bw)
    centres = -half_width + (np.arange(n_bins) + 0.5) * bw

    # Assign pixels to bins according to their distance
    bin_idx = np.floor((d + half_width) / bw).astype(int)
    valid = (bin_idx >= 0) & (bin_idx < n_bins)

    # Count pixels and sum their intensities in each bin
    counts = np.bincount(bin_idx[valid], minlength=n_bins)
    sums = np.bincount(
        bin_idx[valid],
        weights=img[valid],
        minlength=n_bins
    )

    # Calculate mean intensity for each non-empty bin
    non_empty = counts > 0
    esf = np.zeros(n_bins, dtype=float)
    esf[non_empty] = sums[non_empty] / counts[non_empty]

    # Record how many subpixel bins lack any measured pixel centres
    # This quantity is used in the angle-sweep experiment
    n_empty = int(np.sum(~non_empty))

    if np.count_nonzero(non_empty) < 2:
        raise ValueError("Not enough non-empty bins to build ESF")

    # Linearly interpolate empty bins between observed samples outside that range
    # np.interp uses the nearest observed endpoint value
    esf = np.interp(centres, centres[non_empty], esf[non_empty])

    # Track the least populated bin within one pixel of the detected edge
    # Low sample counts can make the ESF more sensitive to noise
    min_count_near_edge = int(np.min(counts[np.abs(centres) <= 1.0]))

    # STEP 3 - LSF: differentiate the ESF and apply a centred Hamming window
    # The central-difference stencil approximates the spatial derivative
    # dividing by bw expresses it per pixel rather than per ESF sample
    lsf = np.convolve(esf, [0.5, 0, -0.5], mode='same') / bw

    # Set the first and last samples to zero
    lsf[0] = 0.0
    lsf[-1] = 0.0

    # Use the strongest absolute slope to locate the LSF peak
    peak_idx = np.argmax(np.abs(lsf))

    # Create a Hamming window centered on the LSF peak
    n = np.arange(len(lsf))
    hamming_window = 0.54 + 0.46 * np.cos(
        2 * np.pi * (n - peak_idx) / (len(lsf) - 1)
    )

    # Apply the Hamming window to the LSF
    lsf_windowed = lsf * hamming_window

    # STEP 4 - MTF: Fourier-transform the windowed LSF
    # RFFT returns nonnegative frequencies for real input, abs takes magnitude
    # Apply the FFT to the windowed LSF
    F = np.abs(np.fft.rfft(lsf_windowed))

    # Convert FFT bins into spatial frequencies, in cycles/pixel
    f = np.fft.rfftfreq(len(lsf_windowed), d=bw)

    # Normalize the MTF so that MTF(0) = 1
    if F[0] == 0:
        raise ValueError("Cannot normalize MTF: zero DC component")

    mtf = F / F[0]

    # Compensate for attenuation introduced by the central-difference stencil
    # Its normalized frequency response is sinc(2 * f * bw)
    correction = np.sinc(2 * f * bw)
    # Prevent very small denominators from amplifying numerical noise excessively
    correction = np.maximum(correction, 0.3)

    # Apply derivative correction
    mtf = mtf / correction

    # Save diagnostics for the validation and angle/noise/JPEG experiments:
    # fitted angle, ESF distances/values, windowed LSF, and ESF bin counts
    info = dict(angle_deg=np.degrees(np.arctan(a)), x=centres, esf=esf, lsf=lsf_windowed,
                empty_bins=n_empty, min_count=min_count_near_edge)
    return f, mtf, info

def mtf50(f, m, level=0.5):
    """STEP 5: Find the first downward MTF crossing of the given level.
       Interpolate between adjacent frequency samples for sub-bin precision.
       If no crossing exists, return NaN.
       """
    # Locate frequencies where the MTF has reached or fallen below the target
    below = np.where(m <= level)[0]

    # Return NaN if MTF never reaches the target level
    if len(below) == 0:
        return np.nan

    # Select the first crossing
    i = below[0]

    # Handle the case where the first sample is already below the level
    if i == 0:
        return float(f[0])

    # Get the two samples surrounding the crossing
    f1, f2 = f[i - 1], f[i]
    m1, m2 = m[i - 1], m[i]

    # Use linear interpolation to estimate the exact crossing frequency
    f50 = f1 + (level - m1) * (f2 - f1) / (m2 - m1)

    return float(f50)


def true_mtf50(sigma=0.6, angle_deg=0.0):
    # exact MTF50 of the test edge: evaluate the true MTF on a very fine frequency grid and find where it crosses 0.5
    f = np.linspace(0, 1, 100001)                          # 0..1 cycles/pixel in very small steps
    return mtf50(f, true_mtf(f, sigma, angle_deg))         # first crossing of 0.5 = true MTF50
