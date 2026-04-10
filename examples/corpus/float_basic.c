extern int printf(const char *fmt, ...);

int main(void) {
    
    float a = 1.5f;
    float b = 2.5f;
    float sum = a + b;
    float product = a * b;
    float quotient = b / a;

    
    int isum = (int)sum;
    printf("%d\n", isum);

    
    float f42 = (float)42;
    int i42 = (int)f42;
    printf("%d\n", i42);

    
    printf("%d\n", 1.0f < 2.0f);
    printf("%d\n", 2.0f < 1.0f);
    printf("%d\n", 1.0f == 1.0f);

    
    float neg = -a;
    int ineg = (int)neg;
    
    printf("%d\n", ineg);

    
    int iprod = (int)product;
    printf("%d\n", iprod);

    
    float c = 5.0f;
    float d = 2.0f;
    int iquot = (int)(c / d);
    printf("%d\n", iquot);

    printf("OK\n");
    return 0;
}
