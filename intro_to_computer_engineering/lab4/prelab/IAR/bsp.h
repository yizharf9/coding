#ifndef _bsp_H_
#define _bsp_H_

#include  <msp430.h>          // MSP430x2xx
// #include  <msp430xG46x.h>  // MSP430x4xx

#define  DataSegStart      0x200
#define  CodeSegStart      0xC000
#define  StackTosStart     0x0400

//timing
#define  Time_Const        0x01AE

#define  k_1_counter        0x1284
#define  k_2_counter        0x2508

#define  Time_1k        0x00B1
#define  Time_2k        0x0052

#define  debounceVal      250
#define  delay_65_5ms      0xFFFF


// LEDs abstraction
#define LEDs              &P1OUT
#define LED_Dir           &P1DIR
#define LED_Sel           &P1SEL


// PushButtons abstraction
#define PBs	           &P2IN 

#define PBs_Sel            &P2SEL 
#define PBs_Dir            &P2DIR 


#define PBs_Flags	   &P2IFG 
#define PBs_Int_Enable	   &P2IE
#define PBs_Edge_Sel       &P2IES

#define PB0                0x10
#define PB1                0x20
#define PB2                0x40
#define PB3                0x80

#endif



