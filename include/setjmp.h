#ifndef _TPCPU_SETJMP_H
#define _TPCPU_SETJMP_H

typedef unsigned int jmp_buf[3];
/* jmp_buf layout:
   [0] = resume stp (stack pointer after return from setjmp)
   [1] = caller sbp (base pointer of setjmp's caller)
   [2] = resume pc  (return address into caller)
*/

int setjmp(jmp_buf env);
void longjmp(jmp_buf env, int val);

#endif /* _TPCPU_SETJMP_H */
