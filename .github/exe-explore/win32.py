"""Minimal Win32 bindings for isolated EXE testing (stdlib ctypes only).

No third-party automation framework: ctypes handles window lookup by PID (never by
versioned title), Job Object containment, SendInput input, and process metrics.
"""
from __future__ import annotations

import ctypes
import os
import time
from ctypes import wintypes
from dataclasses import dataclass

IS_WIN = os.name == "nt"

if IS_WIN:
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    dbghelp = ctypes.WinDLL("dbghelp", use_last_error=True)

    kernel32.GetCurrentProcess.restype = wintypes.HANDLE
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL
    kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.WaitForSingleObject.restype = wintypes.DWORD
    kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel32.GetExitCodeProcess.restype = wintypes.BOOL
    kernel32.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel32.CreateJobObjectW.restype = wintypes.HANDLE
    kernel32.SetInformationJobObject.argtypes = [
        wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD,
    ]
    kernel32.SetInformationJobObject.restype = wintypes.BOOL
    kernel32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel32.AssignProcessToJobObject.restype = wintypes.BOOL
    kernel32.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel32.TerminateJobObject.restype = wintypes.BOOL
    kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel32.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.c_void_p]
    kernel32.Process32FirstW.restype = wintypes.BOOL
    kernel32.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.c_void_p]
    kernel32.Process32NextW.restype = wintypes.BOOL
    kernel32.QueryFullProcessImageNameW.argtypes = [
        wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD),
    ]
    kernel32.QueryFullProcessImageNameW.restype = wintypes.BOOL
    kernel32.GetProcessTimes.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(wintypes.FILETIME),
        ctypes.POINTER(wintypes.FILETIME),
        ctypes.POINTER(wintypes.FILETIME),
        ctypes.POINTER(wintypes.FILETIME),
    ]
    kernel32.GetProcessTimes.restype = wintypes.BOOL
    kernel32.GetProcessHandleCount.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel32.GetProcessHandleCount.restype = wintypes.BOOL
    kernel32.GetNativeSystemInfo.argtypes = [ctypes.c_void_p]
    kernel32.OpenThread.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenThread.restype = wintypes.HANDLE
    kernel32.ResumeThread.argtypes = [wintypes.HANDLE]
    kernel32.ResumeThread.restype = wintypes.DWORD
    kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel32.TerminateProcess.restype = wintypes.BOOL

    psapi.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]
    psapi.GetProcessMemoryInfo.restype = wintypes.BOOL

    user32.SetProcessDpiAwarenessContext.argtypes = [ctypes.c_void_p]
    user32.SetProcessDpiAwarenessContext.restype = wintypes.BOOL
    user32.EnumWindows.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    user32.EnumWindows.restype = wintypes.BOOL
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.IsWindowVisible.restype = wintypes.BOOL
    user32.IsWindow.argtypes = [wintypes.HWND]
    user32.IsWindow.restype = wintypes.BOOL
    user32.IsHungAppWindow.argtypes = [wintypes.HWND]
    user32.IsHungAppWindow.restype = wintypes.BOOL
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.GetWindowRect.restype = wintypes.BOOL
    user32.SetForegroundWindow.argtypes = [wintypes.HWND]
    user32.SetForegroundWindow.restype = wintypes.BOOL
    user32.BringWindowToTop.argtypes = [wintypes.HWND]
    user32.BringWindowToTop.restype = wintypes.BOOL
    user32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.ShowWindow.restype = wintypes.BOOL
    user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.PostMessageW.restype = wintypes.BOOL
    user32.GetGuiResources.argtypes = [wintypes.DWORD, wintypes.DWORD]
    user32.GetGuiResources.restype = wintypes.DWORD
    user32.SendInput.argtypes = [wintypes.UINT, ctypes.c_void_p, ctypes.c_int]
    user32.SendInput.restype = wintypes.UINT
    user32.GetSystemMetrics.argtypes = [ctypes.c_int]
    user32.GetSystemMetrics.restype = ctypes.c_int
    user32.EnumDisplaySettingsW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, ctypes.c_void_p]
    user32.EnumDisplaySettingsW.restype = wintypes.BOOL
    user32.ChangeDisplaySettingsW.argtypes = [ctypes.c_void_p, wintypes.DWORD]
    user32.ChangeDisplaySettingsW.restype = wintypes.LONG

    dbghelp.MiniDumpWriteDump.argtypes = [
        wintypes.HANDLE, wintypes.DWORD, wintypes.HANDLE, wintypes.DWORD,
        ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
    ]
    dbghelp.MiniDumpWriteDump.restype = wintypes.BOOL


# ---- ctypes structs ------------------------------------------------------

class JOBOBJECT_BASIC_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("PerProcessUserTimeLimit", ctypes.c_longlong),
        ("PerJobUserTimeLimit", ctypes.c_longlong),
        ("LimitFlags", wintypes.DWORD),
        ("MinimumWorkingSetSize", ctypes.c_size_t),
        ("MaximumWorkingSetSize", ctypes.c_size_t),
        ("ActiveProcessLimit", wintypes.DWORD),
        ("Affinity", ctypes.c_size_t),
        ("PriorityClass", wintypes.DWORD),
        ("SchedulingClass", wintypes.DWORD),
    ]


class IO_COUNTERS(ctypes.Structure):
    _fields_ = [(n, ctypes.c_ulonglong) for n in (
        "ReadOperationCount", "WriteOperationCount", "OtherOperationCount",
        "ReadTransferCount", "WriteTransferCount", "OtherTransferCount",
    )]


class JOBOBJECT_EXTENDED_LIMIT_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("BasicLimitInformation", JOBOBJECT_BASIC_LIMIT_INFORMATION),
        ("IoInfo", IO_COUNTERS),
        ("ProcessMemoryLimit", ctypes.c_size_t),
        ("JobMemoryLimit", ctypes.c_size_t),
        ("PeakProcessMemoryUsed", ctypes.c_size_t),
        ("PeakJobMemoryUsed", ctypes.c_size_t),
    ]


class PROCESS_MEMORY_COUNTERS_EX(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD),
        ("PageFaultCount", wintypes.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
        ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
        ("PrivateUsage", ctypes.c_size_t),
    ]


class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [
        ("dwSize", wintypes.DWORD),
        ("cntUsage", wintypes.DWORD),
        ("th32ProcessID", wintypes.DWORD),
        ("th32DefaultHeapID", ctypes.c_size_t),
        ("th32ModuleID", wintypes.DWORD),
        ("cntThreads", wintypes.DWORD),
        ("th32ParentProcessID", wintypes.DWORD),
        ("pcPriClassBase", ctypes.c_long),
        ("dwFlags", wintypes.DWORD),
        ("szExeFile", wintypes.WCHAR * 260),
    ]


class STARTUPINFOW(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD),
        ("lpReserved", wintypes.LPWSTR),
        ("lpDesktop", wintypes.LPWSTR),
        ("lpTitle", wintypes.LPWSTR),
        ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD),
        ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD),
        ("dwXCountChars", wintypes.DWORD), ("dwYCountChars", wintypes.DWORD),
        ("dwFillAttribute", wintypes.DWORD), ("dwFlags", wintypes.DWORD),
        ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD),
        ("lpReserved2", ctypes.c_void_p),
        ("hStdInput", wintypes.HANDLE),
        ("hStdOutput", wintypes.HANDLE),
        ("hStdError", wintypes.HANDLE),
    ]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("hProcess", wintypes.HANDLE),
        ("hThread", wintypes.HANDLE),
        ("dwProcessId", wintypes.DWORD),
        ("dwThreadId", wintypes.DWORD),
    ]


if IS_WIN:
    kernel32.CreateProcessW.argtypes = [
        wintypes.LPCWSTR, wintypes.LPWSTR, ctypes.c_void_p, ctypes.c_void_p,
        wintypes.BOOL, wintypes.DWORD, ctypes.c_void_p, wintypes.LPCWSTR,
        ctypes.POINTER(STARTUPINFOW), ctypes.POINTER(PROCESS_INFORMATION),
    ]
    kernel32.CreateProcessW.restype = wintypes.BOOL


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG), ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD), ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD), ("dwExtraInfo", ctypes.c_size_t),
    ]


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD), ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD), ("time", wintypes.DWORD),
        ("dwExtraInfo", ctypes.c_size_t),
    ]


class INPUTUNION(ctypes.Union):
    _fields_ = [("mi", MOUSEINPUT), ("ki", KEYBDINPUT)]


class INPUT(ctypes.Structure):
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", INPUTUNION)]


if IS_WIN:
    assert ctypes.sizeof(INPUT) == 40, f"Unexpected INPUT size {ctypes.sizeof(INPUT)}"

    class DEVMODEW(ctypes.Structure):
        _fields_ = [
            ("dmDeviceName", wintypes.WCHAR * 32),
            ("dmSpecVersion", wintypes.WORD), ("dmDriverVersion", wintypes.WORD),
            ("dmSize", wintypes.WORD), ("dmDriverExtra", wintypes.WORD),
            ("dmFields", wintypes.DWORD),
            ("dmOrientation", ctypes.c_short), ("dmPaperSize", ctypes.c_short),
            ("dmPaperLength", ctypes.c_short), ("dmPaperWidth", ctypes.c_short),
            ("dmScale", ctypes.c_short), ("dmCopies", ctypes.c_short),
            ("dmDefaultSource", ctypes.c_short), ("dmPrintQuality", ctypes.c_short),
            ("dmColor", ctypes.c_short), ("dmDuplex", ctypes.c_short),
            ("dmYResolution", ctypes.c_short), ("dmTTOption", ctypes.c_short),
            ("dmCollate", ctypes.c_short), ("dmFormName", wintypes.WCHAR * 32),
            ("dmLogPixels", wintypes.WORD), ("dmBitsPerPel", wintypes.DWORD),
            ("dmPelsWidth", wintypes.DWORD), ("dmPelsHeight", wintypes.DWORD),
            ("dmDisplayFlags", wintypes.DWORD), ("dmDisplayFrequency", wintypes.DWORD),
            ("dmICMMethod", wintypes.DWORD), ("dmICMIntent", wintypes.DWORD),
            ("dmMediaType", wintypes.DWORD), ("dmDitherType", wintypes.DWORD),
            ("dmReserved1", wintypes.DWORD), ("dmReserved2", wintypes.DWORD),
            ("dmPanningWidth", wintypes.DWORD), ("dmPanningHeight", wintypes.DWORD),
        ]


# ---- constants -----------------------------------------------------------

CREATE_SUSPENDED = 0x00000004
CREATE_UNICODE_ENVIRONMENT = 0x00000400
JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x00002000
JOB_OBJECT_LIMIT_PROCESS_MEMORY = 0x00000100
PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
SYNCHRONIZE = 0x00100000
TH32CS_SNAPPROCESS = 0x00000002
INVALID_HANDLE_VALUE = wintypes.HANDLE(-1).value

VK = {
    "ctrl": 0x11, "shift": 0x10, "alt": 0x12, "esc": 0x1B, "escape": 0x1B,
    "enter": 0x0D, "space": 0x20, "tab": 0x09, "backspace": 0x08,
    "delete": 0x2E, "left": 0x25, "up": 0x26, "right": 0x27, "down": 0x28,
    "home": 0x24, "end": 0x23, "f1": 0x70, "f2": 0x71, "f3": 0x72,
}
for _c in "abcdefghijklmnopqrstuvwxyz0123456789":
    VK[_c] = ord(_c.upper())

INPUT_MOUSE = 0
INPUT_KEYBOARD = 1
KEYEVENTF_KEYUP = 0x0002
MOUSEEVENTF_MOVE = 0x0001
MOUSEEVENTF_LEFTDOWN = 0x0002
MOUSEEVENTF_LEFTUP = 0x0004
MOUSEEVENTF_RIGHTDOWN = 0x0008
MOUSEEVENTF_RIGHTUP = 0x0010
MOUSEEVENTF_WHEEL = 0x0800
MOUSEEVENTF_ABSOLUTE = 0x8000
WM_CLOSE = 0x0010
SW_RESTORE = 9


@dataclass
class WindowInfo:
    hwnd: int
    pid: int
    left: int
    top: int
    right: int
    bottom: int
    visible: bool
    hung: bool
    title: str = ""

    @property
    def width(self) -> int:
        return max(0, self.right - self.left)

    @property
    def height(self) -> int:
        return max(0, self.bottom - self.top)

    @property
    def area(self) -> int:
        return self.width * self.height

    def center(self) -> tuple[int, int]:
        return (self.left + self.width // 2, self.top + self.height // 2)

    def to_dict(self) -> dict:
        return {
            "hwnd": self.hwnd, "pid": self.pid,
            "rect": [self.left, self.top, self.right, self.bottom],
            "w": self.width, "h": self.height,
            "visible": self.visible, "hung": self.hung, "title": self.title,
        }


@dataclass
class ProcessSample:
    pid: int
    name: str
    working_set_mb: float
    private_mb: float
    cpu_seconds: float
    handles: int
    threads: int
    gdi: int
    user: int


def enable_dpi_awareness() -> None:
    if not IS_WIN:
        return
    try:
        if not user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(0xFFFFFFFFFFFFFFFC)):
            ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        ctypes.windll.user32.SetProcessDPIAware()


def screen_size() -> tuple[int, int]:
    if not IS_WIN:
        return (1920, 1080)
    return (user32.GetSystemMetrics(0), user32.GetSystemMetrics(1))


def ensure_good_resolution() -> tuple[int, int, list[tuple[int, int]]]:
    """Pick a comfortable 32-bit resolution on the isolated VM console."""
    cur = screen_size()
    if not IS_WIN:
        return (cur[0], cur[1], [])
    candidates: set[tuple[int, int]] = set()
    modes: list[tuple[int, int]] = []
    for i in range(0, 200):
        dm = DEVMODEW()
        dm.dmSize = ctypes.sizeof(DEVMODEW)
        if not user32.EnumDisplaySettingsW(None, i, ctypes.byref(dm)):
            break
        if dm.dmBitsPerPel == 32 and 1024 <= dm.dmPelsWidth <= 2560:
            pair = (int(dm.dmPelsWidth), int(dm.dmPelsHeight))
            candidates.add(pair)
    for pref in [(1920, 1080), (1600, 900), (1440, 900), (1600, 1200), (1280, 1024), (1280, 800)]:
        if pref in candidates and pref != cur:
            dm = DEVMODEW()
            dm.dmSize = ctypes.sizeof(DEVMODEW)
            dm.dmPelsWidth, dm.dmPelsHeight = pref
            dm.dmBitsPerPel = 32
            dm.dmFields = 0x00080000 | 0x00100000 | 0x00040000  # PELSWIDTH | PELSHEIGHT | BITSPERPEL
            if user32.ChangeDisplaySettingsW(ctypes.byref(dm), 0) == 0:
                time.sleep(1.5)
                cur = screen_size()
                break
    return (cur[0], cur[1], sorted(candidates))


# ---- windows -------------------------------------------------------------

def windows_for_pid(pid: int, only_visible: bool = False) -> list[WindowInfo]:
    out: list[WindowInfo] = []
    if not IS_WIN:
        return out

    EnumProc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def _cb(hwnd, lparam):
        wp = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(wp))
        if wp.value == pid:
            vis = bool(user32.IsWindowVisible(hwnd))
            if not only_visible or vis:
                r = wintypes.RECT()
                user32.GetWindowRect(hwnd, ctypes.byref(r))
                out.append(WindowInfo(
                    hwnd=int(hwnd), pid=int(pid),
                    left=int(r.left), top=int(r.top), right=int(r.right), bottom=int(r.bottom),
                    visible=vis, hung=bool(user32.IsHungAppWindow(hwnd)),
                ))
        return True

    cb = EnumProc(_cb)
    user32.EnumWindows(ctypes.cast(cb, ctypes.c_void_p), 0)
    return out


def window_alive(hwnd: int) -> bool:
    return bool(user32.IsWindow(hwnd)) if IS_WIN else False


def focus_window(hwnd: int) -> None:
    if not IS_WIN:
        return
    user32.ShowWindow(hwnd, SW_RESTORE)
    user32.BringWindowToTop(hwnd)
    user32.SetForegroundWindow(hwnd)


def minimize_foreign_windows() -> None:
    """Minimize unrelated top-level windows (e.g. runner console) on isolated CI VM."""
    if not IS_WIN:
        return
    user32.ShowWindowAsync.argtypes = [wintypes.HWND, ctypes.c_int]
    user32.ShowWindowAsync.restype = wintypes.BOOL
    user32.GetClassNameW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    skip_classes = {"Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd",
                    "Windows.UI.Core.CoreWindow"}
    self_pid = kernel32.GetCurrentProcessId()
    proc_pid = wintypes.DWORD(0)

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def cb(hwnd, _lparam):
        if not user32.IsWindowVisible(hwnd):
            return True
        buf = ctypes.create_unicode_buffer(64)
        user32.GetClassNameW(hwnd, buf, 64)
        if buf.value in skip_classes:
            return True
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(proc_pid))
        if proc_pid.value != self_pid:
            user32.ShowWindowAsync(hwnd, 6)  # SW_MINIMIZE
        return True

    user32.EnumWindows(ctypes.cast(cb, ctypes.c_void_p), 0)


def close_window_graceful(hwnd: int) -> None:
    if IS_WIN and hwnd:
        user32.PostMessageW(hwnd, WM_CLOSE, 0, 0)


def is_hung(hwnd: int) -> bool:
    return bool(user32.IsHungAppWindow(hwnd)) if IS_WIN else False


def write_minidump(pid: int, path: str) -> bool:
    if not IS_WIN:
        return False
    h = kernel32.OpenProcess(
        PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | SYNCHRONIZE, False, pid,
    )
    if not h:
        return False
    try:
        import msvcrt
        with open(path, "wb") as f:
            fh = wintypes.HANDLE(msvcrt.get_osfhandle(f.fileno()))
            ok = dbghelp.MiniDumpWriteDump(h, pid, fh, 2, None, None, None)
            f.flush()
            return bool(ok) and os.path.getsize(path) > 1024
    except Exception:
        return False
    finally:
        kernel32.CloseHandle(h)


# ---- input ---------------------------------------------------------------

def _send(inputs: list[INPUT]) -> None:
    if not IS_WIN or not inputs:
        return
    arr = (INPUT * len(inputs))(*inputs)
    sent = user32.SendInput(len(inputs), arr, ctypes.sizeof(INPUT))
    if sent != len(inputs):
        raise OSError(f"SendInput injected {sent}/{len(inputs)} events (err={ctypes.get_last_error()})")


def move_mouse(x: int, y: int) -> None:
    w, h = screen_size()
    nx = int(round(x * 65535 / max(1, w - 1)))
    ny = int(round(y * 65535 / max(1, h - 1)))
    _send([INPUT(type=INPUT_MOUSE, mi=MOUSEINPUT(
        dx=nx, dy=ny, dwFlags=MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
    ))])


def mouse_down(button: str = "left") -> None:
    flag = MOUSEEVENTF_LEFTDOWN if button == "left" else MOUSEEVENTF_RIGHTDOWN
    _send([INPUT(type=INPUT_MOUSE, mi=MOUSEINPUT(dwFlags=flag))])


def mouse_up(button: str = "left") -> None:
    flag = MOUSEEVENTF_LEFTUP if button == "left" else MOUSEEVENTF_RIGHTUP
    _send([INPUT(type=INPUT_MOUSE, mi=MOUSEINPUT(dwFlags=flag))])


def click(x: int, y: int, button: str = "left", hold_ms: int = 45) -> None:
    move_mouse(x, y)
    time.sleep(0.03)
    mouse_down(button)
    time.sleep(hold_ms / 1000.0)
    mouse_up(button)


def double_click(x: int, y: int) -> None:
    click(x, y)
    time.sleep(0.08)
    click(x, y)


def move_smooth(x1: int, y1: int, x2: int, y2: int, steps: int = 14, delay_s: float = 0.02) -> None:
    for i in range(1, steps + 1):
        t = i / steps
        move_mouse(round(x1 + (x2 - x1) * t), round(y1 + (y2 - y1) * t))
        time.sleep(delay_s)


def drag(x1: int, y1: int, x2: int, y2: int, steps: int = 16, step_delay_s: float = 0.02) -> None:
    move_mouse(x1, y1)
    time.sleep(0.08)
    mouse_down("left")
    try:
        time.sleep(0.08)
        move_smooth(x1, y1, x2, y2, steps=steps, delay_s=step_delay_s)
        time.sleep(0.06)
    finally:
        mouse_up("left")


def release_all_inputs() -> None:
    """Safety release so a stuck modifier/button never survives a scenario."""
    for vk in (0x11, 0x10, 0x12, 0x1B, 0x20):
        _send([INPUT(type=INPUT_KEYBOARD, ki=KEYBDINPUT(wVk=vk, dwFlags=KEYEVENTF_KEYUP))])
    mouse_up("left")
    mouse_up("right")


def scroll_wheel(x: int, y: int, clicks: int = -3) -> None:
    move_mouse(x, y)
    delta = (-120 if clicks < 0 else 120) * abs(clicks)
    _send([INPUT(type=INPUT_MOUSE, mi=MOUSEINPUT(
        mouseData=delta & 0xFFFFFFFF, dwFlags=MOUSEEVENTF_WHEEL,
    ))])


def key_event(vk: int, down: bool) -> None:
    flags = 0 if down else KEYEVENTF_KEYUP
    _send([INPUT(type=INPUT_KEYBOARD, ki=KEYBDINPUT(wVk=vk, dwFlags=flags))])


def press_combo(combo: str, hold_s: float = 0.06) -> None:
    """combo e.g. 'ctrl+shift+s' or 'esc' or 'f3'."""
    parts = [p.strip().lower() for p in combo.split("+") if p.strip()]
    vks: list[int] = []
    for p in parts:
        if p not in VK:
            raise ValueError(f"Unknown key {p!r} in combo {combo!r}")
        vks.append(VK[p])
    for vk in vks[:-1]:
        key_event(vk, True)
        time.sleep(0.02)
    key_event(vks[-1], True)
    time.sleep(hold_s)
    key_event(vks[-1], False)
    for vk in reversed(vks[:-1]):
        key_event(vk, False)
        time.sleep(0.015)


# ---- processes & metrics -------------------------------------------------

class JobHandle:
    def __init__(self, memory_limit_mb: int | None = None):
        self.handle = kernel32.CreateJobObjectW(None, None)
        if not self.handle:
            raise OSError("CreateJobObjectW failed")
        info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION()
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        if memory_limit_mb:
            info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY
            info.ProcessMemoryLimit = int(memory_limit_mb) * 1024 * 1024
        ok = kernel32.SetInformationJobObject(
            self.handle, 9, ctypes.byref(info), ctypes.sizeof(info),
        )
        if not ok:
            self.close()
            raise OSError(f"SetInformationJobObject failed: {ctypes.get_last_error()}")

    def terminate(self) -> None:
        if self.handle:
            kernel32.TerminateJobObject(self.handle, 1)

    def close(self) -> None:
        if self.handle:
            kernel32.CloseHandle(self.handle)
            self.handle = None


def _process_image_name(pid: int) -> str:
    h = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not h:
        return ""
    try:
        buf = ctypes.create_unicode_buffer(1024)
        n = wintypes.DWORD(1024)
        if kernel32.QueryFullProcessImageNameW(h, 0, buf, ctypes.byref(n)):
            return buf.value
    finally:
        kernel32.CloseHandle(h)
    return ""


def snapshot_processes() -> list[dict]:
    """Fast Toolhelp32 process snapshot: pid, ppid, threads, name, exe path."""
    out: list[dict] = []
    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    if not snap or snap == INVALID_HANDLE_VALUE:
        return out
    try:
        pe = PROCESSENTRY32W()
        pe.dwSize = ctypes.sizeof(PROCESSENTRY32W)
        ok = kernel32.Process32FirstW(snap, ctypes.byref(pe))
        while ok:
            pid = int(pe.th32ProcessID)
            out.append({
                "pid": pid,
                "ppid": int(pe.th32ParentProcessID),
                "threads": int(pe.cntThreads),
                "name": str(pe.szExeFile),
            })
            pe.dwSize = ctypes.sizeof(PROCESSENTRY32W)
            ok = kernel32.Process32NextW(snap, ctypes.byref(pe))
    finally:
        kernel32.CloseHandle(snap)
    return out


def descendants_of(root_pid: int, procs: list[dict] | None = None) -> list[int]:
    if procs is None:
        procs = snapshot_processes()
    by_parent: dict[int, list[int]] = {}
    for p in procs:
        by_parent.setdefault(p["ppid"], []).append(p["pid"])
    result: list[int] = []
    stack = [root_pid]
    seen = {root_pid}
    while stack:
        cur = stack.pop()
        for child in by_parent.get(cur, []):
            if child not in seen:
                seen.add(child)
                result.append(child)
                stack.append(child)
    return result


def process_alive(pid: int) -> bool:
    if not IS_WIN:
        return False
    h = kernel32.OpenProcess(SYNCHRONIZE, False, pid)
    if not h:
        return False
    try:
        return kernel32.WaitForSingleObject(h, 0) != 0
    finally:
        kernel32.CloseHandle(h)


def process_exit_code(pid: int) -> int | None:
    h = kernel32.OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not h:
        return None
    try:
        code = wintypes.DWORD(0)
        if kernel32.GetExitCodeProcess(h, ctypes.byref(code)):
            return int(code.value)
        return None
    finally:
        kernel32.CloseHandle(h)


def sample_process(pid: int, name: str = "", threads: int = 0) -> ProcessSample | None:
    h = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_QUERY_INFORMATION, False, pid)
    if not h:
        return None
    try:
        mem = PROCESS_MEMORY_COUNTERS_EX()
        mem.cb = ctypes.sizeof(PROCESS_MEMORY_COUNTERS_EX)
        if not psapi.GetProcessMemoryInfo(h, ctypes.byref(mem), mem.cb):
            return None
        ft = (wintypes.FILETIME * 4)()
        cpu_s = 0.0
        if kernel32.GetProcessTimes(h, ctypes.byref(ft[0]), ctypes.byref(ft[1]), ctypes.byref(ft[2]), ctypes.byref(ft[3])):
            def _t(i):
                return (ft[i].dwHighDateTime << 32) | ft[i].dwLowDateTime
            cpu_s = (_t(2) + _t(3)) / 10_000_000.0
        handles = wintypes.DWORD(0)
        kernel32.GetProcessHandleCount(h, ctypes.byref(handles))
        gdi = int(user32.GetGuiResources(pid, 0))
        usr = int(user32.GetGuiResources(pid, 1))
        return ProcessSample(
            pid=pid, name=name or "process",
            working_set_mb=round(mem.WorkingSetSize / (1024 * 1024), 1),
            private_mb=round(mem.PrivateUsage / (1024 * 1024), 1),
            cpu_seconds=round(cpu_s, 3),
            handles=int(handles.value),
            threads=threads,
            gdi=gdi if gdi else 0,
            user=usr if usr else 0,
        )
    finally:
        kernel32.CloseHandle(h)


def sample_tree(root_pid: int, procs: list[dict] | None = None) -> list[ProcessSample]:
    if procs is None:
        procs = snapshot_processes()
    pids = [root_pid] + descendants_of(root_pid, procs)
    by_pid = {p["pid"]: p for p in procs}
    out: list[ProcessSample] = []
    for pid in pids:
        info = by_pid.get(pid, {})
        s = sample_process(pid, info.get("name", ""), info.get("threads", 0))
        if s is not None:
            out.append(s)
    return out


def kill_process(pid: int) -> bool:
    h = kernel32.OpenProcess(0x0001, False, pid)  # PROCESS_TERMINATE
    if not h:
        return False
    try:
        return bool(kernel32.TerminateProcess(h, 1))
    finally:
        kernel32.CloseHandle(h)


class LaunchedProcess:
    def __init__(self, pid: int, job: JobHandle, h_process: wintypes.HANDLE,
                 stdout_path: str | None = None, stderr_path: str | None = None):
        self.pid = pid
        self.job = job
        self.h_process = h_process
        self.stdout_path = stdout_path
        self.stderr_path = stderr_path

    def terminate_job(self) -> None:
        self.job.terminate()

    def close(self) -> None:
        self.job.terminate()
        kernel32.WaitForSingleObject(self.h_process, 5000)
        if self.h_process:
            kernel32.CloseHandle(self.h_process)
            self.h_process = None
        self.job.close()


def launch_in_job(exe_path: str, args: list[str], cwd: str, env_overrides: dict[str, str],
                  job: JobHandle, stdout_path: str | None = None,
                  stderr_path: str | None = None) -> LaunchedProcess:
    """Create process suspended, bind to kill-on-close Job Object, then resume."""
    import msvcrt
    old_env = {k: os.environ.get(k) for k in env_overrides}
    f_out = open(stdout_path, "wb") if stdout_path else None
    f_err = open(stderr_path, "wb") if stderr_path else None
    try:
        for k, v in env_overrides.items():
            os.environ[k] = str(v)
        si = STARTUPINFOW()
        si.cb = ctypes.sizeof(STARTUPINFOW)
        pi = PROCESS_INFORMATION()
        if f_out is not None and f_err is not None:
            os.set_inheritable(f_out.fileno(), True)
            os.set_inheritable(f_err.fileno(), True)
            si.dwFlags |= 0x00000100  # STARTF_USESTDHANDLES
            si.hStdOutput = wintypes.HANDLE(msvcrt.get_osfhandle(f_out.fileno()))
            si.hStdError = wintypes.HANDLE(msvcrt.get_osfhandle(f_err.fileno()))
            si.hStdInput = wintypes.HANDLE(0)
        cmd = f'"{exe_path}"' + (" " + " ".join(args) if args else "")
        buf = ctypes.create_unicode_buffer(cmd, len(cmd) + 1)
        inherit = bool(f_out is not None and f_err is not None)
        ok = kernel32.CreateProcessW(
            exe_path, buf, None, None, inherit, CREATE_SUSPENDED,
            None, cwd, ctypes.byref(si), ctypes.byref(pi),
        )
    finally:
        for k, v in old_env.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        # Parent closes its copies after CreateProcess; child holds its own inherited handles.
        if f_out is not None:
            f_out.close()
        if f_err is not None:
            f_err.close()
    if not ok:
        job.close()
        raise OSError(f"CreateProcessW failed: {ctypes.get_last_error()}")
    if not kernel32.AssignProcessToJobObject(job.handle, pi.hProcess):
        err = ctypes.get_last_error()
        kernel32.TerminateProcess(pi.hProcess, 1)
        kernel32.CloseHandle(pi.hProcess)
        kernel32.CloseHandle(pi.hThread)
        job.close()
        raise OSError(f"AssignProcessToJobObject failed: {err}")
    if kernel32.ResumeThread(pi.hThread) == 0xFFFFFFFF:
        err = ctypes.get_last_error()
        kernel32.TerminateJobObject(job.handle, 1)
        kernel32.CloseHandle(pi.hProcess)
        kernel32.CloseHandle(pi.hThread)
        job.close()
        raise OSError(f"ResumeThread failed: {err}")
    kernel32.CloseHandle(pi.hThread)
    return LaunchedProcess(int(pi.dwProcessId), job, pi.hProcess, stdout_path, stderr_path)
