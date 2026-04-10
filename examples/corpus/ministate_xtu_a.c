struct CI {
    int *func;
};

struct L {
    int *top;
    struct CI *ci;
};

int gettop(struct L *L) {
    return (int)(L->top - (L->ci->func + 1));
}
