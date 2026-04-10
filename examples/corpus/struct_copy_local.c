int putchar(int c);

struct Point {
    int x;
    int y;
};

int main() {
    struct Point a;
    a.x = 30;
    a.y = 35;

    struct Point b;
    b = a;

    
    a.x = 0;
    a.y = 0;

    
    int result = b.x + b.y;
    
    putchar(result);
    putchar(10);
    return 0;
}
