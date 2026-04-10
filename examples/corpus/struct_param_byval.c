int putchar(int c);

struct Point {
    int x;
    int y;
};

int sum_point(struct Point p) {
    return p.x + p.y;
}

int main() {
    struct Point p;
    p.x = 30;
    p.y = 20;
    int result = sum_point(p);
    
    
    
    
    putchar(result);
    putchar(10);
    return 0;
}
