// Exercise the real kernel POSIX ACL and lease paths without a controller.
#define main helper_main
#include "dualfusion-priv-helper.c"
#undef main
#include <assert.h>
#include <sys/wait.h>

static void denied(const char *command) {
    int pair[2], status;
    assert(!socketpair(AF_UNIX, SOCK_STREAM, 0, pair));
    pid_t child = fork();
    assert(child >= 0);
    if (!child) {
        close(pair[0]);
        assert(dup2(pair[1], 0) == 0);
        char *argv[] = { "dualfusion-acl-helper", "--socket", NULL };
        _exit(helper_main(2, argv));
    }
    close(pair[1]);
    assert(write(pair[0], command, strlen(command)) == (ssize_t)strlen(command));
    assert(!shutdown(pair[0], SHUT_WR));
    char error[4];
    assert(read(pair[0], error, 4) == 4 && !memcmp(error, "ERR\n", 4));
    assert(waitpid(child, &status, 0) == child && WIFEXITED(status) && WEXITSTATUS(status) == 2);
    close(pair[0]);
}

int main(void) {
    char *argv[] = { "dualfusion-acl-helper", "1", NULL };
    assert(helper_main(2, argv) == 2);
    denied("poll 1\n");
    denied("isolate\n");
    denied("rebind_isolate\n");
    denied("poll 1");
    puts("PASS: ACL-only CLI/socket policy and missing device rejection");
    FILE *tmp = tmpfile();
    assert(tmp);
    int fd = fileno(tmp);
    uid_t uid = getuid();
    struct saved saved;
    struct acl acl;
    assert(!fchmod(fd, 0640));
    assert(clamp(fd, uid, &saved) == 1 && saved.size == 0);
    assert(fgetxattr(fd, ACL, &acl, sizeof acl) == 44);
    assert(le16toh(acl.entries[1].e_tag) == ACL_USER && !acl.entries[1].e_perm);
    assert(le32toh(acl.entries[1].e_id) == uid);
    assert(le16toh(acl.entries[3].e_perm) == 4);
    assert(!restore(fd, &saved));
    assert(fgetxattr(fd, ACL, &acl, sizeof acl) < 0 && errno == ENODATA);

    int pair[2];
    assert(!socketpair(AF_UNIX, SOCK_STREAM, 0, pair));
    pid_t pid = fork();
    assert(pid >= 0);
    if (!pid) {
        close(pair[0]);
        assert(dup2(pair[1], 0) == 0);
        close(pair[1]);
        _exit(lease(fd, uid, 0));
    }
    close(pair[1]);
    char ok[3];
    assert(read(pair[0], ok, 3) == 3 && !memcmp(ok, "OK\n", 3));
    acl.entries[1].e_perm = htole16(6);
    assert(!fsetxattr(fd, ACL, &acl, 44, 0));
    struct acl current;
    for (int i = 0; i < 200; i++) {
        assert(fgetxattr(fd, ACL, &current, sizeof current) == 44);
        if (!current.entries[1].e_perm) break;
        usleep(1000);
    }
    assert(!current.entries[1].e_perm);
    close(pair[0]);
    int status;
    assert(waitpid(pid, &status, 0) == pid && !status);
    assert(fgetxattr(fd, ACL, &current, sizeof current) == 44 && !memcmp(&acl, &current, 44));
    // A single mapped uid is sufficient even in a user namespace.
    acl.entries[1] = acl.entries[2];
    acl.entries[2] = entry(ACL_GROUP, 4, getgid());
    assert(!fsetxattr(fd, ACL, &acl, 44, 0));
    assert(clamp(fd, uid, &saved) == 1);
    assert(fgetxattr(fd, ACL, &current, sizeof current) == 52);
    assert(le16toh(current.entries[1].e_tag) == ACL_USER);
    assert(le16toh(current.entries[3].e_tag) == ACL_GROUP);
    assert(!restore(fd, &saved));
    assert(fgetxattr(fd, ACL, &current, sizeof current) == 44 && !memcmp(&acl, &current, 44));
    fclose(tmp);
    puts("PASS: ACL synthesize/remove, uaccess re-clamp, EOF restore, sorted insertion");
}
