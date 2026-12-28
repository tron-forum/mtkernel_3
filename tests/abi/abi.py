#!/usr/bin/env python3
"""Compare what rust/types declares with what the C headers say.

Reads the Rust source and writes two tables in the same order: one in C, filled
in by the C compiler from the headers, and one in Rust. The "C and Rust agree"
test compares them in the running kernel, so every size, alignment, offset and
value is checked for each processor and configuration that is tested.

It also fails if a public type or constant of the headers has no Rust
counterpart, so that a new one cannot be forgotten.

    abi.py OUTPUT_DIRECTORY     writes abi_table.c and abi_table.rs
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TYPES = ROOT / 'rust/types/src'
CONFIG = [ROOT / 'config/config.h', ROOT / 'config/config_func.h']

# Headers whose types and constants must all be in Rust
HEADERS = ['include/tk/typedef.h', 'include/tk/errno.h', 'include/tk/syscall.h',
           'include/tk/dbgspt.h', 'include/tk/syslib.h', 'include/sys/queue.h',
           'kernel/knlinc/kernel.h', 'kernel/tkernel/winfo.h', 'kernel/tkernel/timer.h',
           'include/tk/sysdepend/cpu/core/armv7m/cpudef.h',
           'include/tk/sysdepend/cpu/core/riscv/cpudef.h']
CONSTANT_PREFIXES = ('E_', 'TA_', 'TTS_', 'TTW_', 'TWF_', 'TCYC_', 'TALM_', 'TSS_', 'TPW_',
                     'TSK_', 'TPRI_', 'TD_', 'TDK_', 'TDA_', 'TDC_', 'TDV_', 'TDN_', 'TN_',
                     'L_', 'TMO_', 'DDS_', 'TDE_')
# C names that are deliberately not in Rust
NOT_PORTED = {
    '_B', '_H', '_W', '_D', '_UB', '_UH', '_UW', '_UD',    # volatile access
    'LSYSTIM',      # internal to timer.c, ported with it
    'size_t',       # usize
}
# Rust names with no C counterpart to compare with
RUST_ONLY = {'KLOCKWAIT', 'KLOCKED', 'TRUE', 'FALSE'}
# Bit fields: C cannot take their offset; checked by hand below
BIT_FIELDS = {('TCB', 'klock'), ('T_DEVREQ', 'cmd_abort')}

C_CONDITIONS = {
    'target_arch = "arm"': 'defined(CPU_CORE_ARMV7M)',
    'target_arch = "riscv32"': 'defined(CPU_CORE_RISCV)',
    'use_func_td_inf_tsk': 'defined(USE_FUNC_TD_INF_TSK)',
}


def split_terms(text):
    """Split at the commas that are not inside parentheses."""
    terms, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        depth += (ch == '(') - (ch == ')')
        if ch == ',' and depth == 0:
            terms.append(text[start:i].strip())
            start = i + 1
    return terms + [text[start:].strip()]


def c_term(cfg):
    """One Rust cfg predicate as a C preprocessor expression."""
    compound = re.fullmatch(r'(all|not)\((.*)\)', cfg)
    if not compound:
        return C_CONDITIONS.get(cfg, cfg.upper())
    if compound[1] == 'not':
        return f'!({c_term(compound[2])})'
    return '(' + ' && '.join(c_term(t) for t in split_terms(compound[2])) + ')'


def c_condition(cfgs):
    return ' && '.join(c_term(cfg) for cfg in cfgs)


def parse_rust():
    """Items as (kind, name, fields, cfgs); fields are (name, cfgs)."""
    items = []
    for path in sorted(TYPES.glob('*.rs')):
        if path.name == 'lib.rs':
            continue
        cfgs, body = [], None
        for line in path.read_text().splitlines():
            line = line.strip()
            if line.startswith('//') or not line:
                continue
            cfg = re.fullmatch(r'#\[cfg\((.*)\)\]', line)
            if cfg:
                cfgs.append(cfg[1])
                continue
            if line.startswith('#['):
                continue
            if body is not None:
                field = re.match(r'pub (\w+):', line)
                if field:
                    body.append((field[1], cfgs))
                elif line == '}':
                    body = None
                cfgs = []
                continue
            item = re.match(r'pub (struct|union|const|type) (\w+)', line)
            if item:
                kind, name = item.groups()
                fields = []
                items.append((kind, name, fields, cfgs))
                if kind in ('struct', 'union'):
                    body = fields
            cfgs = []
    return items


def config_names():
    names = []
    for path in CONFIG:
        text = path.read_text(errors='replace')
        for name in re.findall(r'^\s*#define\s+((?:CNF|USE|CHK)_\w+)[ \t]+[(\d-]', text, re.M):
            if name not in names:
                names.append(name)
    return names


def check_complete(items):
    rust = {name for _, name, _, _ in items} | NOT_PORTED
    missing = []
    for header in HEADERS:
        text = re.sub(r'/\*.*?\*/', '', (ROOT / header).read_text(errors='replace'), flags=re.S)
        names = re.findall(r'^\s*\}\s*(\w+)\s*;', text, re.M)
        names += re.findall(r'^typedef\s+[\w \t\*]+?[ \t\*](\w+)\s*;', text, re.M)
        names += [n for n in re.findall(r'^\s*#define\s+([A-Z]\w*)[ \t]+(?:\(?-?\d|ERCD)', text, re.M)
                  if n.startswith(CONSTANT_PREFIXES)]
        names += re.findall(r'^\s*(TDE_\w+)\s*=', text, re.M)
        missing += [f'{header}: {n}' for n in dict.fromkeys(names) if n not in rust]
    if missing:
        sys.exit('abi.py: not in rust/types:\n  ' + '\n  '.join(missing))


def entries(items):
    """(label, C expression, Rust expression, cfgs) for each thing to compare."""
    for kind, name, fields, cfgs in items:
        if name in RUST_ONLY:
            continue
        rs = f'trs_types::{name}'
        if kind == 'const':
            yield name, f'(UW)({name})', f'{rs} as u32', cfgs
        elif kind == 'type':
            yield f'sizeof {name}', f'sizeof({name})', f'size_of::<{rs}>() as u32', cfgs
            if name not in ('FP', 'FUNCP', 'CBACK'):
                yield f'align {name}', f'__alignof__({name})', f'align_of::<{rs}>() as u32', cfgs
        else:
            yield f'sizeof {name}', f'sizeof({name})', f'size_of::<{rs}>() as u32', cfgs
            yield f'align {name}', f'__alignof__({name})', f'align_of::<{rs}>() as u32', cfgs
            for field, field_cfgs in fields:
                if (name, field) in BIT_FIELDS:
                    continue
                both = cfgs + field_cfgs
                yield (f'{name}.{field} offset', f'__builtin_offsetof({name}, {field})',
                       f'offset_of!({rs}, {field}) as u32', both)
                yield (f'{name}.{field} size', f'sizeof((({name}*)0)->{field})',
                       f'size_of_field(|p: *const {rs}| unsafe {{ addr_of!((*p).{field}) }})', both)
    for name in config_names():
        yield name, f'(UW)({name})', f'trs_types::config::{name} as u32', []
    # Bit fields, by where they are and what they look like in memory
    yield ('TCB.klock offset', '__builtin_offsetof(TCB, wspec) - 4',
           'offset_of!(trs_types::TCB, klock) as u32', [])
    yield 'TCB.klockwait bit', 'klock_word(1, 0)', 'trs_types::KLOCKWAIT', []
    yield 'TCB.klocked bit', 'klock_word(0, 1)', 'trs_types::KLOCKED', []
    yield ('T_DEVREQ.cmd offset', '__builtin_offsetof(T_DEVREQ, devid) + sizeof(ID)',
           'offset_of!(trs_types::T_DEVREQ, cmd_abort) as u32', [])
    yield 'T_DEVREQ.cmd bits', 'devreq_word(-3, 0)', 'devreq(-3, false).cmd_abort', []
    yield 'T_DEVREQ.abort bit', 'devreq_word(0, 1)', 'devreq(0, true).cmd_abort', []
    yield 'T_DEVREQ.cmd value', '(UW)-3', 'devreq(-3, true).cmd() as u32', []


C_HEAD = '''/* Written by tests/abi/abi.py */
#include <tk/tkernel.h>
#include <tk/dbgspt.h>
#include "kernel.h"
#include "task.h"
#include "ready_queue.h"
#include "wait.h"
#include "klock.h"

static UW klock_word( int wait, int held )
{
	static TCB	tcb;

	tcb.klockwait = wait;
	tcb.klocked = held;
	return *(UW*)((UB*)&tcb + __builtin_offsetof(TCB, wspec) - 4);
}

static UW devreq_word( int cmd, int abort )
{
	static T_DEVREQ	req;

	req.cmd = cmd;
	req.abort = abort;
	return *(UW*)((UB*)&req + __builtin_offsetof(T_DEVREQ, devid) + sizeof(ID));
}

/* Put the next value in the table */
#define V(label, value)	if ( names != NULL ) names[n] = label; \\
			if ( values != NULL ) values[n] = (value); \\
			n++;

INT abi_c_table( const char **names, UW *values )
{
	INT	n = 0;

'''

RS_HEAD = '''// Written by tests/abi/abi.py
use core::mem::{align_of, offset_of, size_of};
use core::ptr::addr_of;

fn size_of_field<T, U>(_: fn(*const T) -> *const U) -> u32 {
    size_of::<U>() as u32
}

fn devreq(cmd: i32, abort: bool) -> trs_types::T_DEVREQ {
    // All fields are integers and pointers, for which zero is valid
    let mut req: trs_types::T_DEVREQ = unsafe { core::mem::zeroed() };
    req.set_cmd(cmd);
    req.set_abort(abort);
    req
}
'''


def main():
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    items = parse_rust()
    check_complete(items)
    table = list(entries(items))

    c = [C_HEAD]
    rs = []
    for label, c_value, rs_value, cfgs in table:
        if cfgs:
            c.append(f'#if {c_condition(cfgs)}\n')
        c.append(f'\tV("{label}", {c_value})\n')
        if cfgs:
            c.append('#endif\n')
        rs.extend(f'    #[cfg({cfg})]\n' for cfg in cfgs)
        rs.append(f'    add(b"{label}\\0", {rs_value});\n')
    c.append('\treturn n;\n}\n')
    rs_text = RS_HEAD + '''
/// Fill in up to `max` names and values, and return how many there are. The
/// table is too large for a task's stack, so it goes straight to the caller.
///
/// # Safety
/// Both arrays have room for `max` entries.
#[no_mangle]
pub unsafe extern "C" fn knl_rs_abi(names: *mut *const u8, values: *mut u32, max: i32) -> i32 {
    let mut count = 0;
    let mut add = |name: &'static [u8], value: u32| {
        if count < max {
            names.add(count as usize).write(name.as_ptr());
            values.add(count as usize).write(value);
        }
        count += 1;
    };
''' + ''.join(rs) + '''    count
}
'''
    for name, text in (('abi_table.c', ''.join(c)), ('abi_table.rs', rs_text)):
        path = out / name
        if not path.exists() or path.read_text() != text:
            path.write_text(text)


if __name__ == '__main__':
    main()
