// Single request per connection. The client supplies a pinned fd, never a path.
#define _GNU_SOURCE
#include <dirent.h>
#include <endian.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <linux/hidraw.h>
#include <linux/posix_acl.h>
#include <linux/posix_acl_xattr.h>
#include <poll.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/inotify.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include <sys/vfs.h>
#include <sys/xattr.h>
#include <time.h>
#include <unistd.h>

#define DEVICES "/sys/bus/usb/devices"
#define DRIVER "/sys/bus/usb/drivers/usbhid"
#define OC_PARAM "/sys/module/dualfusion_usb_oc/parameters/overclock"
#define JSPOLL "/sys/module/usbhid/parameters/jspoll"

static int sysfs(int fd) {
    struct statfs st;
    return fd >= 0 && !fstatfs(fd, &st) && st.f_type == 0x62656572; /* SYSFS_MAGIC */
}

static int put(int dir, const char *file, const char *value) {
    int fd = openat(dir, file, O_WRONLY | O_NOFOLLOW | O_CLOEXEC);
    if (fd < 0) return -1;
    size_t n = strlen(value);
    int ok = sysfs(fd) && write(fd, value, n) == (ssize_t)n;
    return close(fd) || !ok ? -1 : 0;
}

static int matches(int dir, const char *attr, const char *expected) {
    char buf[8];
    int fd = openat(dir, attr, O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
    if (fd < 0) return 0;
    ssize_t n = read(fd, buf, sizeof buf);
    close(fd);
    return n == (ssize_t)strlen(expected) && !memcmp(buf, expected, n);
}

static int sony(int iface) {
    return sysfs(iface) && matches(iface, "bInterfaceClass", "03\n") &&
        matches(iface, "../idVendor", "054c\n") &&
        (matches(iface, "../idProduct", "0ce6\n") ||
         matches(iface, "../idProduct", "0df2\n"));
}

static int rebind(int driver, int iface, const char *name) {
    if (!sony(iface)) return 0;
    if (faccessat(driver, name, F_OK, 0) == 0) {
        if (put(driver, "unbind", name)) return -1;
    } else if (faccessat(iface, "driver", F_OK, 0) == 0) {
        return 0; /* Never take over another driver's interface. */
    }
    /* A previous bind may have failed. Recheck the pinned device. */
    return !sony(iface) || put(driver, "bind", name);
}

static int set_poll(const char *value) {
    int oc = !access(OC_PARAM, F_OK);
    if (oc && put(AT_FDCWD, OC_PARAM, value)) return 1;
    if ((!oc || !access(JSPOLL, F_OK)) && put(AT_FDCWD, JSPOLL, value)) return 1;

    int driver = open(DRIVER, O_DIRECTORY | O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
    if (oc && driver < 0 && errno == ENOENT) return 0;
    if (!sysfs(driver)) return 1;

    /* Unlike the driver directory, the USB bus also lists unbound interfaces. */
    DIR *devices = opendir(DEVICES);
    if (!devices || !sysfs(dirfd(devices))) return 1;
    int failed = 0;
    struct dirent *entry;
    while ((entry = readdir(devices))) {
        const char *name = entry->d_name;
        if (!strchr(name, ':') || strspn(name, "0123456789-.:") != strlen(name)) continue;
        int iface = openat(dirfd(devices), name, O_DIRECTORY | O_RDONLY | O_CLOEXEC);
        if (iface < 0) {
            if (errno != ENOENT) failed = 1;
            continue;
        }
        if (rebind(driver, iface, name) && !faccessat(dirfd(devices), name, F_OK, 0)) {
            fputs("DualFusion: USB rebind failed; retry or reconnect the controller.\n", stderr);
            failed = 1;
        }
        close(iface);
    }
    closedir(devices);
    close(driver);
    return failed;
}

#define ACL "system.posix_acl_access"
typedef struct posix_acl_xattr_entry Entry;
struct acl {
    unsigned int version;
    Entry entries[512];
};
struct saved {
    struct acl acl;
    ssize_t size; // zero means no extended ACL
};

static Entry entry(unsigned tag, unsigned perm, uid_t id) {
    return (Entry){ htole16(tag), htole16(perm & 7), htole32(id) };
}

// Kernel ACLs are sorted by tag then uid. Keep the group mask and all
// unrelated entries intact, including when uaccess changes the seat.
static int clamp(int fd, uid_t uid, struct saved *saved) {
    struct acl acl;
    ssize_t size = fgetxattr(fd, ACL, &acl, sizeof acl);
    int count;
    if (size < 0) {
        struct stat st;
        if (errno != ENODATA || fstat(fd, &st)) return -1;
        size = 0;
        acl.version = htole32(POSIX_ACL_XATTR_VERSION);
        acl.entries[0] = entry(ACL_USER_OBJ, st.st_mode >> 6, -1);
        acl.entries[1] = entry(ACL_GROUP_OBJ, st.st_mode >> 3, -1);
        acl.entries[2] = entry(ACL_MASK, st.st_mode >> 3, -1);
        acl.entries[3] = entry(ACL_OTHER, st.st_mode, -1);
        count = 4;
    } else {
        if (size < 4 || (size - 4) % sizeof(Entry)) return -1;
        count = (size - 4) / sizeof(Entry);
    }
    int i = 1;
    while (i < count && le16toh(acl.entries[i].e_tag) == ACL_USER &&
           le32toh(acl.entries[i].e_id) < uid) i++;
    Entry *user = &acl.entries[i];
    int found = i < count && le16toh(user->e_tag) == ACL_USER && le32toh(user->e_id) == uid;
    if (found && !user->e_perm) return 0; // our own IN_ATTRIB
    struct saved before = { .size = size };
    memcpy(&before.acl, &acl, size);
    if (!found) {
        if (count >= 512 || i >= count) return -1;
        memmove(user + 1, user, (count - i) * sizeof *user);
        count++;
    }
    *user = entry(ACL_USER, 0, uid);
    if (fsetxattr(fd, ACL, &acl, 4 + count * sizeof *user, 0)) return -1;
    *saved = before;
    return 1;
}

static int restore(int fd, const struct saved *saved) {
    if (!saved->size) return fremovexattr(fd, ACL);
    return fsetxattr(fd, ACL, &saved->acl, saved->size, 0);
}

static int controller(int fd, char *device) {
    struct stat st;
    struct hidraw_devinfo info;
    char path[128], link[128] = {0}, phys[128] = {0};
    if (fstat(fd, &st) || !S_ISCHR(st.st_mode) ||
        (fcntl(fd, F_GETFL) & O_ACCMODE) != O_RDWR) return 0;
    snprintf(path, sizeof path, "/sys/dev/char/%u:%u/subsystem",
             major(st.st_rdev), minor(st.st_rdev));
    if (readlink(path, link, sizeof link - 1) <= 0 || !strrchr(link, '/') ||
        strcmp(strrchr(link, '/'), "/hidraw")) return 0;
    snprintf(path, sizeof path, "/sys/dev/char/%u:%u/device",
             major(st.st_rdev), minor(st.st_rdev));
    return realpath(path, device) && ioctl(fd, HIDIOCGRAWPHYS(sizeof phys), phys) >= 0 &&
        strncmp(phys, "dualfusion/", 11) && ioctl(fd, HIDIOCGRAWINFO, &info) >= 0 &&
        (info.bustype == 3 || info.bustype == 5) && info.vendor == 0x054c &&
        (info.product == 0x0ce6 || info.product == 0x0df2);
}

static int reopen_hid(int hid, const char *device) {
    int dir = openat(hid, "hidraw", O_DIRECTORY | O_RDONLY | O_CLOEXEC);
    if (dir < 0) return -1;
    DIR *nodes = fdopendir(dir);
    if (!nodes) { close(dir); return -1; }
    int fd = -1;
    struct dirent *node;
    while ((node = readdir(nodes))) {
        const char *name = node->d_name;
        if (strncmp(name, "hidraw", 6) || !name[6] || name[6 + strspn(name + 6, "0123456789")]) continue;
        char path[PATH_MAX], parent[PATH_MAX];
        snprintf(path, sizeof path, "/dev/%s", name);
        fd = open(path, O_RDWR | O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW);
        if (fd < 0) continue;
        if (controller(fd, parent) && !strcmp(parent, device)) break;
        close(fd);
        fd = -1;
    }
    closedir(nodes);
    return fd;
}

// Cycle the HID driver only. Never unbind the USB or Bluetooth transport.
static int evict(int old, const char *device) {
    const char *id = strrchr(device, '/') + 1;
    char path[PATH_MAX], resolved[PATH_MAX];
    if (strlen(id) < 16 || (strncmp(id, "0003:", 5) && strncmp(id, "0005:", 5)) ||
        (strncmp(id + 5, "054C:0CE6.", 10) && strncmp(id + 5, "054C:0DF2.", 10)) ||
        id[15 + strspn(id + 15, "0123456789ABCDEF")]) return -1;
    snprintf(path, sizeof path, "/sys/bus/hid/devices/%s", id);
    if (!realpath(path, resolved) || strcmp(device, resolved)) return -1;
    int hid = open(device, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (!sysfs(hid)) return -1;
    int driver = openat(hid, "driver", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (!sysfs(driver)) return -1;
    struct stat st, allowed;
    if (fstat(driver, &st)) return -1;
    const char *drivers[] = { "/sys/bus/hid/drivers/playstation", "/sys/bus/hid/drivers/hid-generic" };
    for (int i = 0; i < 2; i++) {
        if (!stat(drivers[i], &allowed) && st.st_dev == allowed.st_dev && st.st_ino == allowed.st_ino) {
            close(old);
            if (put(driver, "unbind", id) || put(driver, "bind", id)) return -1;
            for (int retry = 0; retry < 40; retry++) {
                int fd = reopen_hid(hid, device);
                if (fd >= 0) return fd;
                usleep(5000);
            }
            break;
        }
    }
    return -1;
}

union ancillary {
    struct cmsghdr align;
    char bytes[CMSG_SPACE(sizeof(int))];
};

static int request(char *line, int *fd) {
    size_t used = 0;
    while (used < 64) {
        union ancillary control;
        struct iovec io = { line + used, 64 - used };
        struct msghdr msg = { .msg_iov = &io, .msg_iovlen = 1,
            .msg_control = control.bytes, .msg_controllen = sizeof control.bytes };
        ssize_t n = recvmsg(0, &msg, MSG_CMSG_CLOEXEC);
        if (n <= 0 || msg.msg_flags & MSG_CTRUNC || memchr(line + used, 0, n)) return -1;
        for (struct cmsghdr *c = CMSG_FIRSTHDR(&msg); c; c = CMSG_NXTHDR(&msg, c)) {
            if (*fd >= 0 || c->cmsg_level != SOL_SOCKET || c->cmsg_type != SCM_RIGHTS ||
                c->cmsg_len != CMSG_LEN(sizeof(int))) return -1;
            memcpy(fd, CMSG_DATA(c), sizeof *fd);
        }
        used += n;
        if (line[used - 1] == '\n') { line[used] = 0; return 0; }
    }
    return -1;
}

static int reply(int fd) {
    union ancillary control = {0};
    struct iovec io = { (void *)"OK\n", 3 };
    struct msghdr msg = { .msg_iov = &io, .msg_iovlen = 1 };
    if (fd >= 0) {
        msg.msg_control = control.bytes;
        msg.msg_controllen = sizeof control.bytes;
        struct cmsghdr *c = CMSG_FIRSTHDR(&msg);
        c->cmsg_level = SOL_SOCKET;
        c->cmsg_type = SCM_RIGHTS;
        c->cmsg_len = CMSG_LEN(sizeof fd);
        memcpy(CMSG_DATA(c), &fd, sizeof fd);
    }
    return sendmsg(0, &msg, MSG_NOSIGNAL) == 3 ? 0 : -1;
}

static long long millis(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000LL + ts.tv_nsec / 1000000;
}

static int lease(int fd, uid_t uid, int rebound) {
    char path[64], events[4096];
    snprintf(path, sizeof path, "/proc/self/fd/%d", fd);
    int watch = inotify_init1(IN_CLOEXEC);
    if (watch < 0 || inotify_add_watch(watch, path, IN_ATTRIB) < 0) return 1;
    struct saved saved = { .size = -1 };
    int changed = clamp(fd, uid, &saved);
    if (changed < 0) return 1;
    struct pollfd fds[] = { {0, POLLIN, 0}, {watch, POLLIN, 0} };
    long long ready = millis() + (rebound ? 80 : 0);
    int sent = 0, failed = 0;
    for (;;) {
        int wait = sent ? -1 : (int)(ready - millis());
        if (!sent && wait <= 0) {
            if (reply(rebound ? fd : -1)) break;
            sent = 1;
            wait = -1;
        }
        int n = poll(fds, 2, wait);
        if (n < 0 && errno == EINTR) continue;
        if (n < 0) { failed = 1; break; }
        if (fds[1].revents) {
            if (read(watch, events, sizeof events) <= 0 || (changed = clamp(fd, uid, &saved)) < 0) {
                failed = 1;
                break;
            }
            if (changed) ready = millis();
        }
        if (fds[0].revents) break;
    }
    if (saved.size >= 0 && restore(fd, &saved)) return 1;
    return failed;
}

static int reject(int status) {
    send(0, "ERR\n", 4, MSG_NOSIGNAL);
    return status;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    // Compile-time separation for capability wrappers: argv[0] alone is caller-controlled.
    const char *suffix = "dualfusion-acl-helper";
    size_t len = strlen(argv[0]), tail = strlen(suffix);
    int acl_only = len >= tail && !strcmp(argv[0] + len - tail, suffix);
#ifdef ACL_ONLY
    acl_only = 1;
#endif
    if (!strcmp(argv[1], "0") || !strcmp(argv[1], "1"))
        return acl_only ? 2 : set_poll(argv[1]);
#ifdef POLL_ONLY
    return 2;
#endif
    if (strcmp(argv[1], "--socket")) return 2;
    struct ucred cred;
    int type, domain, fd = -1;
    socklen_t size = sizeof type;
    if (getsockopt(0, SOL_SOCKET, SO_TYPE, &type, &size) || type != SOCK_STREAM ||
        getsockopt(0, SOL_SOCKET, SO_DOMAIN, &domain, &size) || domain != AF_UNIX) return 2;
    size = sizeof cred;
    if (getsockopt(0, SOL_SOCKET, SO_PEERCRED, &cred, &size)) return 2;
#ifdef ACL_ONLY
    if (cred.uid != getuid()) return reject(2);
#endif
    char line[65], path[PATH_MAX];
    alarm(5); // Bound incomplete requests; a live lease has no timeout.
    if (request(line, &fd)) return reject(2);
    alarm(0);
    if (!strcmp(line, "poll 0\n") || !strcmp(line, "poll 1\n")) {
        snprintf(path, sizeof path, "/run/systemd/users/%u", cred.uid);
        if (acl_only || fd >= 0 || (cred.uid != getuid() &&
            (cred.uid < 1000 || access(path, F_OK)))) return reject(2);
        if (set_poll(line[5] == '1' ? "1" : "0")) return reject(1);
        return reply(-1) != 0;
    }
    int rebound = !strcmp(line, "rebind_isolate\n");
    if ((!rebound && strcmp(line, "isolate\n")) || !controller(fd, path)) return reject(2);
    if (rebound && (fd = evict(fd, path)) < 0) return reject(1);
    if (lease(fd, cred.uid, rebound)) return reject(1);
    return 0;
}
