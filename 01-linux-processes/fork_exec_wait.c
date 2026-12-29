#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <sys/types.h>
#include <sys/wait.h>

int main(void) {
    printf("[Start] Initial Process PID: %d\n", getpid());

    pid_t pid = fork();

    if (pid < 0) {
        perror("fork failed");
        exit(EXIT_FAILURE);
    } else if (pid == 0) {
        printf("[Child]  PID: %d | PPID: %d | Replacing image with 'ls -lh'...\n",
               getpid(), getppid());
        char *args[] = {"ls", "-lh", NULL};
        execvp(args[0], args);
        perror("execvp failed");
        exit(EXIT_FAILURE);
    } else {
        // Uncomment to observe a zombie process using: ps aux | grep Z
        // sleep(10);

        int status;
        pid_t wpid = waitpid(pid, &status, 0);
        if (wpid == -1) {
            perror("waitpid failed");
            exit(EXIT_FAILURE);
        }
        if (WIFEXITED(status)) {
            printf("[Parent %d] Child %d exited normally with status: %d\n",
                   getpid(), wpid, WEXITSTATUS(status));
        } else if (WIFSIGNALED(status)) {
            printf("[Parent %d] Child %d was killed by signal: %d\n",
                   getpid(), wpid, WTERMSIG(status));
        }
    }
    return 0;
}
