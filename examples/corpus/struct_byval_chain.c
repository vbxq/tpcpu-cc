int putchar(int c);

struct Vec2 {
    int x;
    int y;
};

struct Vec2 add_vec(struct Vec2 a, struct Vec2 b) {
    struct Vec2 result;
    result.x = a.x + b.x;
    result.y = a.y + b.y;
    return result;
}

int main() {
    struct Vec2 v1;
    v1.x = 10;
    v1.y = 20;

    struct Vec2 v2;
    v2.x = 5;
    v2.y = 30;

    struct Vec2 sum = add_vec(v1, v2);
    
    int result = sum.x + sum.y;
    
    putchar(result);
    putchar(10);
    return 0;
}
