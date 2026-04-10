struct Point { int x; int y; };
int get_x(void) { struct Point p; p.x = 42; return p.x; }
