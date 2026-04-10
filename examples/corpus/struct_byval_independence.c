int putchar(int c);

struct Pair {
    int a;
    int b;
};

int modify_and_sum(struct Pair p) {
    p.a = 100;
    p.b = 200;
    return p.a + p.b;
}

int main() {
    struct Pair original;
    original.a = 30;
    original.b = 35;

    int inner = modify_and_sum(original);
    

    
    int outer = original.a + original.b;
    
    putchar(outer);
    putchar(10);
    return 0;
}
