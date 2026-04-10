int putchar(int c);

struct Node {
    int val;
    int *ptr;
};

struct Node make_node(int v, int *p) {
    struct Node n;
    n.val = v;
    n.ptr = p;
    return n;
}

int read_node(struct Node n) {
    return n.val + *n.ptr;
}

int main() {
    int x = 35;
    struct Node n = make_node(30, &x);
    int result = read_node(n);
    
    putchar(result);
    putchar(10);
    return 0;
}
