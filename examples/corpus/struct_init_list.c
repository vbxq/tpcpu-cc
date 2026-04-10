int putchar(int c);

struct Point {
    int x;
    int y;
};

int main() {
    struct Point p = {30, 35};
    int result = p.x + p.y;
    
    putchar(result);
    putchar(10);
    return 0;
}
