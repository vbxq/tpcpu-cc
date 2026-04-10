/*
 * ctype.c, character classification functions for TPCPU-CC.
 *
 * All functions accept int to handle EOF (-1) safely
 * Classification functions return 0 for EOF and out-of-range values
 * Conversion functions return the input unchanged if not applicable
 */

int isspace(int c) {
    return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == 12 || c == 11;
}

int isdigit(int c) {
    return c >= '0' && c <= '9';
}

int isupper(int c) {
    return c >= 'A' && c <= 'Z';
}

int islower(int c) {
    return c >= 'a' && c <= 'z';
}

int isalpha(int c) {
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
}

int isalnum(int c) {
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9');
}

int toupper(int c) {
    if (c >= 'a' && c <= 'z') return c - 32;
    return c;
}

int tolower(int c) {
    if (c >= 'A' && c <= 'Z') return c + 32;
    return c;
}

int isprint(int c) {
    return c >= 32 && c <= 126;
}

int isgraph(int c) {
    return c > 32 && c <= 126;
}

int iscntrl(int c) {
    return (c >= 0 && c < 32) || c == 127;
}

int isxdigit(int c) {
    return (c >= '0' && c <= '9') || (c >= 'A' && c <= 'F') || (c >= 'a' && c <= 'f');
}

int ispunct(int c) {
    return (c >= 32 && c <= 126) && !((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9')) && c != ' ';
}
