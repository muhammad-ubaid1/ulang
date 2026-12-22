// Linux only. Keep the Python driver's memory out of each child's peak RSS.
#define _GNU_SOURCE
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static double now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) exit(2);
    return (double)t.tv_sec + 1e-9 * (double)t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    pid_t pid;
    struct rusage usage;
    int status;
    double start = now();
    if (posix_spawnp(&pid, argv[1], NULL, NULL, argv + 1, environ)) return 2;
    if (wait4(pid, &status, 0, &usage) != pid) return 2;
    double elapsed = now() - start;
    if (!WIFEXITED(status) || WEXITSTATUS(status)) return 1;
    fprintf(stderr, "%.6f %ld\n", elapsed * 1000, usage.ru_maxrss);
    return 0;
}
