#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <signal.h>
#include <unistd.h>

volatile sig_atomic_t keep_running = 1;

void handle_sigterm(int sig) {
    (void)sig;
    const char msg[] = "\n[Handler] Caught SIGTERM (15)! Cleaning up gracefully...\n";
    write(STDOUT_FILENO, msg, sizeof(msg) - 1);
    keep_running = 0;
}

int main(void) {
    struct sigaction sa;
    sa.sa_handler = handle_sigterm;
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = 0;

    if (sigaction(SIGTERM, &sa, NULL) == -1) {
        perror("sigaction(SIGTERM) failed");
        exit(EXIT_FAILURE);
    }
    if (sigaction(SIGKILL, &sa, NULL) == -1) {
        perror("[Expected Error] Cannot catch SIGKILL (9)");
    }

    printf("Process running with PID: %d\n", getpid());
    while (keep_running) {
        printf("Working... (PID %d)\n", getpid());
        sleep(3);
    }
    printf("[Main] Loop exited cleanly after SIGTERM.\n");
    return 0;
}
