#!/usr/bin/env python3
"""Line coverage of kernel/tkernel from the three test variants.

Run through "make -C tests coverage". QEMU logs every block of code it
translates, which is every block that was executed; the addresses are mapped
back to source lines with the ELF files. Exits non-zero if a line that is not
listed in UNREACHABLE did not run.
"""
import collections
import os
import re
import subprocess
import sys

TESTS = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(TESTS)
AREA = 'kernel/tkernel/'

# Lines that no input can execute: (file, line) -> (source text, reason).
# The text is checked so that an edit to the file cannot silently move them.
NEVER_NULL = 'knl_GetResCB() returns the address of a static variable'
ALWAYS_OK = 'the function called just above always returns E_OK'
NO_RETURN = 'follows knl_force_dispatch(), which never returns'
UNREACHABLE = {
    ('deviceio.c', 228): ('ercd = E_CTX;', NEVER_NULL),
    ('deviceio.c', 229): ('goto err_ret1;', NEVER_NULL),
    ('deviceio.c', 911): ('ercd = E_CTX;', NEVER_NULL),
    ('deviceio.c', 912): ('goto err_ret1;', NEVER_NULL),
    ('device.c', 520): ('goto err_ret;', ALWAYS_OK),
    ('device.c', 526): ('goto err_ret;', ALWAYS_OK),
    ('device.c', 532): ('goto err_ret;', ALWAYS_OK),
    ('task_manage.c', 276): ('_dummy[0] = _dummy[_dummy[0]];', NO_RETURN),
    ('task_manage.c', 278): ('}', NO_RETURN),
}


def output(*cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, **kw).stdout


def executed(log):
    ran, addr = set(), 0
    with open(log) as f:
        for line in f:
            if line.startswith('0x'):
                addr = int(line.split(':')[0], 16)
            elif line.startswith('OBJD-T:'):
                size = len(line.split()[1]) // 2
                ran.update(range(addr, addr + size, 2))
                addr += size
    if not ran:
        sys.exit(f'{log}: no executed code found (QEMU log format changed?)')
    return ran


def main(variants):
    lines = collections.defaultdict(bool)
    for v in variants:
        elf = os.path.join(TESTS, 'build', v, 'kernel_tests.elf')
        ran = executed(os.path.join(TESTS, 'build', v, 'in_asm.log'))
        dis = output('arm-none-eabi-objdump', '-d', elf)
        addrs = [int(m.group(1), 16) for m in
                 re.finditer(r'^\s+([0-9a-f]+):\t[0-9a-f ]+\t(?!\.)', dis, re.M)]
        where = output('arm-none-eabi-addr2line', '-e', elf,
                       input='\n'.join(map(hex, addrs))).splitlines()
        for addr, loc in zip(addrs, where):
            path, _, num = loc.split(' ')[0].rpartition(':')
            path = os.path.relpath(os.path.normpath(path), ROOT)
            if path.startswith(AREA) and path.endswith('.c') and num.isdigit() and num != '0':
                lines[path[len(AREA):], int(num)] |= addr in ran

    bad = False
    for (name, num), (text, _) in UNREACHABLE.items():
        with open(os.path.join(ROOT, AREA, name), errors='replace') as f:
            actual = f.read().split('\n')[num - 1].strip()
        if actual != text or lines.get((name, num)):
            print(f'stale UNREACHABLE entry: {name}:{num}')
            bad = True

    total = len(lines)
    run = sum(lines.values())
    dead = sum(1 for k in UNREACHABLE if k in lines and not lines[k])
    for name, num in sorted(k for k, hit in lines.items() if not hit and k not in UNREACHABLE):
        print(f'not run: {AREA}{name}:{num}')
        bad = True
    print(f'{AREA}: {run} of {total} lines run ({100 * run / total:.2f}%), '
          f'{dead} unreachable, {total - run - dead} missed')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
