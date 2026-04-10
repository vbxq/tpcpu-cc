struct CI {
    int *func;
};

struct L {
    int *top;
    struct CI *ci;
};

float verfn(struct L *L) {
    (void)L;
    return 504.0f;
}

int gettop(struct L *L) {
    return (int)(L->top - (L->ci->func + 1));
}
