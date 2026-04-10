int putchar(int c);

struct Point {
    int x;
    int y;
};

struct Point make_point(int x, int y) {
    struct Point p;
    p.x = x;
    p.y = y;
    return p;
}

int main() {
    struct Point p = make_point(30, 35);
    int result = p.x + p.y;
    
    putchar(result);
    putchar(10);
    return 0;
}
