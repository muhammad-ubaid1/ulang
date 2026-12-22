#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    if (argc != 3) return 1;
    char *end;
    long n = strtol(argv[1], &end, 10);
    if (*end || end == argv[1] || n < 0 || n > 10000000) return 1;
    long mode = strtol(argv[2], &end, 10);
    if (*end || end == argv[2] || mode < 0 || mode > 1) return 1;
    int64_t state = 1;
    if (mode == 0) {
        for (long i = 0; i < n; ++i)
            state = state * 48271 % 2147483647;
    } else {
        size_t capacity = 0, len = 0;
        int64_t *data = NULL;
        for (long i = 0; i < n; ++i) {
            if (len == capacity) {
                capacity = capacity ? capacity * 2 : 4;
                int64_t *next = realloc(data, capacity * sizeof(*next));
                if (!next) {
                    free(data);
                    return 1;
                }
                data = next;
            }
            data[len++] = state = state * 48271 % 2147483647;
        }
        while (len > 0)
            state = (state + data[--len]) % 2147483647;
        free(data);
    }
    printf("%" PRId64 "\n", state);
    return 0;
}
