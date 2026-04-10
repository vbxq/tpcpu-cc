/*
 * tpcpu_time.h, TPCPU clock functions.
 *
 * Phobos: real clocks via syscall.
 * Standalone: stubs returning 0.
 */

#ifndef _TPCPU_TIME_H
#define _TPCPU_TIME_H

unsigned int tpcpu_time_seconds(void);
unsigned int tpcpu_time_millis(void);
unsigned int tpcpu_time_tenths_ms(void);
unsigned int tpcpu_time_hundredths_ms(void);
unsigned int tpcpu_time_micros(void);

#endif /* _TPCPU_TIME_H */
