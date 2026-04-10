#include "stdio.h"

enum Color { RED, GREEN, BLUE };

int color_to_char(int c) {
    switch (c) {
        case RED:
            return 82;   
        case GREEN:
            return 71;   
        case BLUE:
            return 66;   
        default:
            return 63;   
    }
}

int main() {
    int r = color_to_char(RED);
    int g = color_to_char(GREEN);
    int b = color_to_char(BLUE);
    int x = color_to_char(99);

    
    if (r == 82 && g == 71 && b == 66 && x == 63) {
        putchar(69);  
    } else {
        putchar(70);  
    }
    putchar(10);
    return 0;
}
