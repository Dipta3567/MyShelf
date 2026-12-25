"""Starts a program on its own invisible Windows desktop, and ends it when this script ends.

    python scripts/dev/hidden_desktop.py program.exe [arguments...]

A test copy of MyShelf then never comes in front of the work on the screen, and never receives
the keys that somebody types there. No administrator rights are needed.

To imitate a weak PC, for the program and everything that it starts together:
    MYSHELF_TEST_MEMORY=1500   megabytes at most; Windows refuses more
    MYSHELF_TEST_CORES=12,13   only these processor cores
The most memory that was used is written to memory.txt beside the program.
"""
import ctypes
import msvcrt
import os
import subprocess
import sys
from ctypes import wintypes

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
user = ctypes.WinDLL("user32", use_last_error=True)


class StartupInfo(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("reserved", wintypes.LPWSTR), ("desktop", wintypes.LPWSTR), ("title", wintypes.LPWSTR)] + \
               [(name, wintypes.DWORD) for name in ("x", "y", "w", "h", "cw", "ch", "fill", "flags")] + \
               [("show", wintypes.WORD), ("size2", wintypes.WORD), ("reserved2", ctypes.c_void_p),
                ("stdin", wintypes.HANDLE), ("stdout", wintypes.HANDLE), ("stderr", wintypes.HANDLE)]


class ProcessInfo(ctypes.Structure):
    _fields_ = [("process", wintypes.HANDLE), ("thread", wintypes.HANDLE), ("pid", wintypes.DWORD), ("tid", wintypes.DWORD)]


class JobLimits(ctypes.Structure):  # JOBOBJECT_EXTENDED_LIMIT_INFORMATION, 64 bit
    _fields_ = [("times", ctypes.c_int64 * 2), ("flags", wintypes.DWORD), ("set_min", ctypes.c_size_t), ("set_max", ctypes.c_size_t),
                ("processes", wintypes.DWORD), ("cores", ctypes.c_size_t), ("priority", wintypes.DWORD), ("scheduling", wintypes.DWORD),
                ("io", ctypes.c_uint64 * 6), ("process_memory", ctypes.c_size_t), ("job_memory", ctypes.c_size_t),
                ("process_peak", ctypes.c_size_t), ("job_peak", ctypes.c_size_t)]


def check(value, what):
    if not value:
        raise ctypes.WinError(ctypes.get_last_error(), what)
    return value


def main():
    user.CreateDesktopW.restype = wintypes.HANDLE
    kernel.CreateJobObjectW.restype = wintypes.HANDLE
    kernel.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    kernel.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel.ResumeThread.argtypes = [wintypes.HANDLE]
    kernel.QueryInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p]
    name = f"myshelf-test-{os.getpid()}"
    check(user.CreateDesktopW(name, None, None, 0, 0x10000000, None), "desktop")  # GENERIC_ALL
    # The job is closed with this script, and takes the program and its children with it.
    job = check(kernel.CreateJobObjectW(None, None), "job")
    limits = JobLimits(flags=0x2000)
    memory, cores = int(os.environ.get("MYSHELF_TEST_MEMORY") or 0), os.environ.get("MYSHELF_TEST_CORES")
    if memory:
        limits.flags |= 0x200
        limits.job_memory = memory << 20
    if cores:
        limits.flags |= 0x10
        limits.cores = sum(1 << int(core) for core in cores.split(","))
    check(kernel.SetInformationJobObject(job, 9, ctypes.byref(limits), ctypes.sizeof(limits)), "job limits")
    start, info = StartupInfo(cb=ctypes.sizeof(StartupInfo), desktop=name), ProcessInfo()
    # What the program writes as errors, also its last words before a crash.
    messages = open(os.path.join(os.path.dirname(sys.argv[1]), "stderr.txt"), "ab")
    os.set_inheritable(messages.fileno(), True)
    start.flags = 0x100  # STARTF_USESTDHANDLES
    handle = msvcrt.get_osfhandle(messages.fileno())
    os.set_handle_inheritable(handle, True)
    start.stdout = start.stderr = handle
    line = ctypes.create_unicode_buffer(subprocess.list2cmdline(sys.argv[1:]))
    check(kernel.CreateProcessW(None, line, None, None, True, 0x4, None, None, ctypes.byref(start), ctypes.byref(info)), "start")
    check(kernel.AssignProcessToJobObject(job, info.process), "job")
    kernel.ResumeThread(info.thread)
    while kernel.WaitForSingleObject(info.process, 1000):
        if memory and kernel.QueryInformationJobObject(job, 9, ctypes.byref(limits), ctypes.sizeof(limits), None):
            with open(os.path.join(os.path.dirname(sys.argv[1]), "memory.txt"), "w") as note:
                note.write(f"{limits.job_peak >> 20}")
    # Says how the program ended. 0 is a normal end, a large number a crash.
    code = wintypes.DWORD()
    check(kernel.GetExitCodeProcess(wintypes.HANDLE(info.process), ctypes.byref(code)), "exit code")
    if code.value:
        print(f"THE PROGRAM CRASHED: exit code 0x{code.value:08X}", file=sys.stderr, flush=True)


main()
