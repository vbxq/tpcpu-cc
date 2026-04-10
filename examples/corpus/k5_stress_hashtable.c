#include "stdio.h"
#include "stdlib.h"
#include "string.h"

struct nlist {
    struct nlist *next;
    char *name;
    int defn;
};

enum { HASHSIZE = 31 };

unsigned hash(char *s) {
    unsigned hashval = 0;
    while ((int)*s != 0) {
        hashval = (unsigned)*s + 31 * hashval;
        s++;
    }
    return hashval % 31;
}

char *my_strdup(char *s) {
    unsigned len = strlen(s);
    char *p = (char *)malloc(len + 1);
    if (p != 0) {
        memcpy(p, s, len + 1);
    }
    return p;
}

struct nlist *lookup(struct nlist **table, char *s) {
    struct nlist *np;
    np = table[hash(s)];
    while (np != 0) {
        if (strcmp(s, np->name) == 0) {
            return np;
        }
        np = np->next;
    }
    return 0;
}

struct nlist *install(struct nlist **table, char *name, int defn) {
    struct nlist *np;
    unsigned hashval;

    np = lookup(table, name);
    if (np == 0) {
        np = (struct nlist *)malloc(12);
        if (np == 0) {
            return 0;
        }
        np->name = my_strdup(name);
        if (np->name == 0) {
            free(np);
            return 0;
        }
        hashval = hash(name);
        np->next = table[hashval];
        table[hashval] = np;
    }
    np->defn = defn;
    return np;
}

int main(void) {
    struct nlist **table;
    struct nlist *found;

    table = (struct nlist **)malloc(124);
    if (table == 0) {
        putchar(79); 
        putchar(10);
        return 1;
    }
    memset(table, 0, 124);

    

    install(table, "alpha", 1);
    found = lookup(table, "alpha");
    if (found != 0 && found->defn == 1) { putchar(75); } else { putchar(70); }

    install(table, "beta", 2);
    found = lookup(table, "beta");
    if (found != 0 && found->defn == 2) { putchar(75); } else { putchar(70); }

    install(table, "gamma", 3);
    found = lookup(table, "gamma");
    if (found != 0 && found->defn == 3) { putchar(75); } else { putchar(70); }

    install(table, "delta", 4);
    found = lookup(table, "delta");
    if (found != 0 && found->defn == 4) { putchar(75); } else { putchar(70); }

    install(table, "epsilon", 5);
    found = lookup(table, "epsilon");
    if (found != 0 && found->defn == 5) { putchar(75); } else { putchar(70); }

    install(table, "zeta", 6);
    found = lookup(table, "zeta");
    if (found != 0 && found->defn == 6) { putchar(75); } else { putchar(70); }

    install(table, "eta", 7);
    found = lookup(table, "eta");
    if (found != 0 && found->defn == 7) { putchar(75); } else { putchar(70); }

    install(table, "theta", 8);
    found = lookup(table, "theta");
    if (found != 0 && found->defn == 8) { putchar(75); } else { putchar(70); }

    install(table, "iota", 9);
    found = lookup(table, "iota");
    if (found != 0 && found->defn == 9) { putchar(75); } else { putchar(70); }

    install(table, "kappa", 10);
    found = lookup(table, "kappa");
    if (found != 0 && found->defn == 10) { putchar(75); } else { putchar(70); }

    
    found = lookup(table, "alpha");
    if (found == 0 || found->defn != 1) {
        putchar(88); 
    }
    found = lookup(table, "epsilon");
    if (found == 0 || found->defn != 5) {
        putchar(89); 
    }

    putchar(10);
    return 0;
}
