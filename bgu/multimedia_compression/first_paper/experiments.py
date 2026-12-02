"""Run the lab experiments (A-D given, E written by us) and write figures + results.json.
Run:  python experiments.py   (from the folder that holds sfr_lab.py)"""
# Libraries: json for results.json, numpy for math, matplotlib for the figures ('Agg' = save to files, no window)
import json, numpy as np, matplotlib; matplotlib.use('Agg'); import matplotlib.pyplot as plt, matplotlib.ticker
# Our slanted-edge functions (edge generator, sfr(), mtf50(), noise, JPEG)
import sfr_lab as L
# Blur of the optics (Gaussian sigma in pixels) and the default edge angle in degrees
SIG, ANG = 0.6, 5.0
# Common frequency grid 0..1 cycles/pixel, so all measured MTFs can be compared point by point
FF = np.linspace(0, 1, 401)
# Dictionary of all results, saved to results.json at the end; first entry is the exact MTF50 (0.2807)
res = {'true_mtf50': L.true_mtf50(SIG, ANG)}
# Helper: measure an image with sfr() and return (MTF on the grid FF, its MTF50, extra info from sfr)
def curve(img): f, m, i = L.sfr(img); return np.interp(FF, f, m), L.mtf50(f, m), i
# Exact MTF of the test edge on the same grid (the ground truth)
truth = L.true_mtf(FF, SIG, ANG)
# The noiseless 5 deg test edge as a float image (used in A, C and D)
clean = L.render_edge(angle_deg=ANG, sigma=SIG)

# ---- A: validation, noiseless float image
# Measure the clean float edge: if sfr() is correct, mA must match the truth
mA, m50A, iA = curve(clean)
# Figure A: the edge image, its ESF, its LSF and the measured vs. true MTF
fig, ax = plt.subplots(1, 4, figsize=(18, 4.2))
ax[0].imshow(L.to_uint8(clean), cmap='gray', vmin=0, vmax=255); ax[0].set_title(f'Synthetic edge, {ANG}°, σ={SIG} px')
ax[1].plot(iA['x'], iA['esf'], '.-', ms=3); ax[1].set_xlim(-6, 6); ax[1].set_title('ESF (4× oversampled)'); ax[1].set_xlabel('distance [px]')
ax[2].plot(iA['x'], iA['lsf'] / iA['lsf'].max(), '.-', ms=3); ax[2].set_xlim(-6, 6); ax[2].set_title('LSF (windowed)'); ax[2].set_xlabel('distance [px]')
ax[3].plot(FF, truth, 'k', lw=3, alpha=.35, label='ground truth'); ax[3].plot(FF, mA, 'C0', label='measured')
ax[3].plot(FF, 20 * np.abs(mA - truth), 'C3', lw=1, label='|error| × 20'); ax[3].axvline(.5, color='gray', lw=.8)
ax[3].set_xlim(0, 1); ax[3].set_ylim(0, 1.05); ax[3].legend(); ax[3].set_xlabel('cycles/pixel'); ax[3].set_title('MTF')
for a in ax[1:]: a.grid(alpha=.3)
plt.tight_layout(); plt.savefig('fig_A_validation.png', dpi=110); plt.close()
# Validation numbers: MTF50, largest error up to Nyquist (must be < 0.01) and the fitted edge angle
res['A'] = dict(mtf50=m50A, max_err_to_nyquist=float(np.abs(mA - truth)[FF <= .5].max()), angle_est=iA['angle_deg'])

# ---- B: angle sweep
# Edge angles to test, including the 'bad' ones with tan = 1/3, 1/2 and 1
angles = [0, 1, 2, 5, 10, 18.43, 22, 26.57, 30, 40, 45]
B = []
# For every angle: render the edge, measure it, compare with the true MTF for that angle and count empty bins
for a in angles:
    m, m50, i = curve(L.render_edge(angle_deg=a, sigma=SIG)); t = L.true_mtf(FF, SIG, a)
    B.append(dict(angle=a, mtf50=m50, true50=L.true_mtf50(SIG, a), max_err=float(np.abs(m - t)[FF <= .5].max()), empty_bins=i['empty_bins']))
res['B'] = B
# Figure B: largest error vs. angle (log scale), labelled with the number of empty bins
fig, ax = plt.subplots(figsize=(7, 4))
ax.semilogy([b['angle'] for b in B], [max(b['max_err'], 1e-4) for b in B], 'o-')
for b in B: ax.annotate(f"{b['empty_bins']}", (b['angle'], max(b['max_err'], 1e-4)), textcoords='offset points', xytext=(0, 7), ha='center', fontsize=8)
ax.set_xlabel('edge angle [deg]'); ax.set_ylabel('max |MTF error| up to Nyquist'); ax.grid(alpha=.3, which='both')
ax.set_title('Angle sweep (labels = empty ¼-px bins)'); plt.tight_layout(); plt.savefig('fig_B_angle.png', dpi=110); plt.close()

# ---- C: noise sweep, 30 fixed seeds per level, 8-bit quantised
# Noise levels in DN and 30 fixed seeds, so every level uses exactly the same random patterns
levels, seeds = [0, 1, 2, 4, 8], range(30)
C = {}
fig, ax = plt.subplots(1, 2, figsize=(13, 4.5))
# For every noise level: add noise, round to 8 bit, measure 30 times, keep the curves (cs) and MTF50 values (ms)
for sn, col in zip(levels, plt.cm.viridis(np.linspace(0, .9, len(levels)))):
    cs, ms = [], []
    for s in seeds:
        m, m50, _ = curve(L.to_uint8(L.add_noise(clean, sn, seed=s))); cs.append(m); ms.append(m50)
    # Statistics over the 30 seeds: mean and std of MTF50, noise floor (mean MTF at 0.6-1 cy/px), spread at Nyquist
    cs = np.array(cs); C[sn] = dict(mtf50_mean=float(np.mean(ms)), mtf50_std=float(np.std(ms)),
        floor_0p6_1=float(cs[:, FF > .6].mean()), mtf_nyq_std=float(cs[:, np.argmin(abs(FF - .5))].std()))
    # Left plot: mean MTF with a +-1 std band for this noise level
    ax[0].plot(FF, cs.mean(0), color=col, label=f'σn={sn} DN (SNR={153/max(sn,1e-9):.0f})' if sn else 'σn=0 (8-bit only)')
    ax[0].fill_between(FF, cs.mean(0) - cs.std(0), cs.mean(0) + cs.std(0), color=col, alpha=.2)
ax[0].plot(FF, truth, 'k--', lw=1, label='truth'); ax[0].set_xlim(0, 1); ax[0].set_ylim(0, 1.05)
ax[0].set_xlabel('cycles/pixel'); ax[0].set_title('MTF vs noise (mean ± 1 std over 30 seeds)'); ax[0].legend(fontsize=8); ax[0].grid(alpha=.3)
# Right plot: MTF50 with error bars vs. noise, and the noise floor on a second y axis
ax[1].errorbar(levels, [C[k]['mtf50_mean'] for k in levels], [C[k]['mtf50_std'] for k in levels], fmt='o-', capsize=4, label='MTF50')
ax[1].axhline(res['true_mtf50'], color='k', ls='--', lw=1, label='true MTF50')
ax2 = ax[1].twinx(); ax2.plot(levels, [C[k]['floor_0p6_1'] for k in levels], 's-', color='C3', label='mean MTF 0.6–1 cy/px (noise floor)')
ax2.set_ylabel('noise floor', color='C3'); ax[1].set_xlabel('noise σn [DN]'); ax[1].set_ylabel('MTF50 [cy/px]'); ax[1].grid(alpha=.3)
ax[1].legend(loc='upper left', fontsize=8); ax2.legend(loc='lower right', fontsize=8); ax[1].set_title('MTF50 stays unbiased; spread and floor grow')
plt.tight_layout(); plt.savefig('fig_C_noise.png', dpi=110); plt.close()
res['C'] = {str(k): v for k, v in C.items()}

# ---- D: JPEG quality sweep, with and without the SAME noise (σn=2, seed 0)
# JPEG quality settings to test, from almost no compression (100) to very strong (5)
Qs = [100, 95, 90, 75, 50, 30, 20, 10, 5]
D = {}
fig, ax = plt.subplots(1, 3, figsize=(19, 4.8))
# Run the whole sweep twice: clean image (solid lines) and the same image with 2 DN noise, seed 0 (dashed)
for sn, ls in [(0, '-'), (2, '--')]:
    base = L.to_uint8(L.add_noise(clean, sn, seed=0)); rows = []
    for q, col in zip(Qs, plt.cm.plasma(np.linspace(0, .85, len(Qs)))):
        # Compress and decode with quality q, then measure the MTF of the decoded image
        dec, bpp = L.jpeg(base, q); m, m50, _ = curve(dec)
        # Error of the decoded image compared with the clean original
        rmse = float(np.sqrt(np.mean((dec - clean) ** 2)))
        rows.append(dict(Q=q, bpp=bpp, mtf50=m50, mtf_nyq=float(np.interp(.5, FF, m)), max_mtf=float(m.max()), rmse_vs_clean=rmse))
        if sn == 0: ax[0].plot(FF, m, color=col, label=f'Q={q} ({bpp:.2f} bpp)')
    D[sn] = rows
    # Middle plot: MTF50 vs. bits per pixel; right plot: MTF50 vs. Q
    ax[1].plot([r['bpp'] for r in rows], [r['mtf50'] for r in rows], 'o' + ls, label=f'σn={sn} DN')
    ax[2].plot([r['Q'] for r in rows], [r['mtf50'] for r in rows], 'o' + ls, label=f'σn={sn} DN')
ax[0].plot(FF, truth, 'k--', lw=1.2, label='truth'); ax[0].set_xlim(0, 1); ax[0].set_ylim(0, 1.15); ax[0].axvline(.5, color='gray', lw=.8)
ax[0].set_xlabel('cycles/pixel'); ax[0].set_title('JPEG: MTF vs quality (noiseless)'); ax[0].legend(fontsize=7, ncol=2); ax[0].grid(alpha=.3)
for a, xl in [(ax[1], 'bits per pixel'), (ax[2], 'JPEG quality Q')]:
    a.axhline(res['true_mtf50'], color='k', ls=':', lw=1, label='true MTF50'); a.set_xlabel(xl); a.set_ylabel('MTF50 [cy/px]'); a.grid(alpha=.3); a.legend(fontsize=8)
ax[1].set_xscale('log'); ax[1].xaxis.set_major_formatter(matplotlib.ticker.FormatStrFormatter('%g')); ax[1].xaxis.set_minor_formatter(matplotlib.ticker.NullFormatter()); ax[1].set_xticks([0.15,0.2,0.3,0.5,1,2,4]); ax[1].set_title('MTF50 vs bitrate'); ax[2].set_title('MTF50 vs Q'); ax[2].invert_xaxis()
plt.tight_layout(); plt.savefig('fig_D_jpeg.png', dpi=110); plt.close()
res['D'] = {str(k): v for k, v in D.items()}

# ---- E: is JPEG linear? same edge at three contrasts, compressed at Q=90 and Q=30
# If JPEG were a linear system, the MTF would not depend on the contrast of the edge:
# a weaker edge would just give a weaker output, and after normalising the MTF to 1 at f=0
# all contrasts would give the same curve. Here we check if that is true.

# The three contrasts we test: (dark level, light level, name of the ratio), all in DN
contrasts = [(20, 200, '10:1'), (51, 204, '4:1'), (120, 150, '1.25:1')]
E = {}                                    # here we save the MTF50 of each of the 6 cases
fig, ax = plt.subplots(figsize=(8, 5))

# Outer loop: the two JPEG qualities (Q=90 = light compression, drawn with a solid line;
# Q=30 = strong compression, drawn with a dashed line)
for q, ls in [(90, '-'), (30, '--')]:
    # Inner loop: the three contrasts, each one gets its own colour
    for (dark, light, lab), col in zip(contrasts, ['C0', 'C1', 'C2']):
        # Make the same edge as before (same angle and same blur), only the dark/light levels change
        img = L.render_edge(angle_deg=ANG, sigma=SIG, dark=dark, light=light)
        # Round to 8 bit (like a real camera image), then compress with JPEG and decode it back
        dec, bpp = L.jpeg(L.to_uint8(img), q)
        # Measure the MTF of the decoded image with our sfr() and find its MTF50
        m, m50, _ = curve(dec)
        # Save the result with a name like 'Q90 4:1'
        E[f'Q{q} {lab}'] = m50
        # Draw this MTF curve, with its MTF50 in the legend
        ax.plot(FF, m, ls, color=col, label=f'Q={q}, {dark}/{light} DN ({lab}): MTF50={m50:.3f}')

# Draw the true MTF for comparison, and a grey line at Nyquist (0.5 cycles/pixel)
ax.plot(FF, truth, 'k:', lw=1.5, label=f'truth: MTF50={res["true_mtf50"]:.3f}')
ax.axvline(.5, color='gray', lw=.8)
# Axis limits, labels, title, grid and legend
ax.set_xlim(0, 1); ax.set_ylim(0, 1.15); ax.set_xlabel('cycles/pixel'); ax.set_ylabel('MTF')
ax.set_title('JPEG: same edge at three contrasts (solid Q=90, dashed Q=30)'); ax.grid(alpha=.3); ax.legend(fontsize=8)
# Save the figure and store the six MTF50 values in the results
plt.tight_layout(); plt.savefig('fig_E_contrast.png', dpi=110); plt.close()
res['E'] = E

json.dump(res, open('results.json', 'w'), indent=1, default=float)
print(json.dumps(res, indent=1, default=lambda o: round(float(o), 4)))
