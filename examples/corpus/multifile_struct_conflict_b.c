struct Point { int a; int b; };
int get_a(void) { struct Point p; p.a = 99; return p.a; }
