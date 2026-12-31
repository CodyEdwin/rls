//! `ls`-style permission string formatting.

/// Format a Unix mode as a 10-character `ls -l` mode string.
pub fn filemode(mode: u32) -> String {
    let mut out = String::with_capacity(10);

    out.push(match mode & 0o170000 {
        0o140000 => 's',
        0o120000 => 'l',
        0o100000 => '-',
        0o060000 => 'b',
        0o040000 => 'd',
        0o020000 => 'c',
        0o010000 => 'p',
        _ => '?',
    });

    let rwx = |bits: u32| -> [char; 3] {
        [
            if bits & 0o4 != 0 { 'r' } else { '-' },
            if bits & 0o2 != 0 { 'w' } else { '-' },
            if bits & 0o1 != 0 { 'x' } else { '-' },
        ]
    };

    let user = rwx((mode >> 6) & 0o7);
    let group = rwx((mode >> 3) & 0o7);
    let other = rwx(mode & 0o7);

    out.push(user[0]);
    out.push(user[1]);
    out.push(exec_or_special(user[2], mode & 0o4000 != 0, 's', 'S'));
    out.push(group[0]);
    out.push(group[1]);
    out.push(exec_or_special(group[2], mode & 0o2000 != 0, 's', 'S'));
    out.push(other[0]);
    out.push(other[1]);
    out.push(exec_or_special(other[2], mode & 0o1000 != 0, 't', 'T'));

    out
}

fn exec_or_special(exec: char, special: bool, special_exec: char, special_no_exec: char) -> char {
    if !special {
        exec
    } else if exec == 'x' {
        special_exec
    } else {
        special_no_exec
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_files() {
        assert_eq!(filemode(0o100644), "-rw-r--r--");
        assert_eq!(filemode(0o100755), "-rwxr-xr-x");
        assert_eq!(filemode(0o100000), "----------");
    }

    #[test]
    fn directories_and_symlinks() {
        assert_eq!(filemode(0o040755), "drwxr-xr-x");
        assert_eq!(filemode(0o120777), "lrwxrwxrwx");
        assert_eq!(filemode(0o010644), "prw-r--r--");
        assert_eq!(filemode(0o020644), "crw-r--r--");
        assert_eq!(filemode(0o060644), "brw-r--r--");
        assert_eq!(filemode(0o140644), "srw-r--r--");
    }

    #[test]
    fn setuid_setgid_sticky() {
        assert_eq!(filemode(0o104755), "-rwsr-xr-x");
        assert_eq!(filemode(0o104644), "-rwSr--r--");
        assert_eq!(filemode(0o102755), "-rwxr-sr-x");
        assert_eq!(filemode(0o041777), "drwxrwxrwt");
        assert_eq!(filemode(0o041776), "drwxrwxrwT");
    }
}
