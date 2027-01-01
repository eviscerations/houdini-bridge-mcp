"""The Houdini window's own pixels on Windows, for capture_ui."""

import struct
import sys


def window_pixels(mw):
    """Windows: the Houdini window as Windows composed it, asked from that ONE window (PrintWindow with
    PW_RENDERFULLCONTENT) — no screen is read, so whatever sits in front of it cannot appear, and the GL
    panes (network editor, 3D viewport) come along, which Qt's own grab leaves black. Returns a QPixmap
    of the client area, or None (other system, minimised window, nothing drawn) -> caller uses the grab."""
    if sys.platform != "win32" or mw.isMinimized():
        return None
    try:
        import ctypes as C
        from ctypes import wintypes as W
        u, g = C.WinDLL("user32"), C.WinDLL("gdi32")
        ptr = C.c_void_p
        for fn, args, res in (
                (u.GetClientRect, (ptr, ptr), W.BOOL), (u.GetDC, (ptr,), ptr), (u.ReleaseDC, (ptr, ptr), C.c_int),
                (u.PrintWindow, (ptr, ptr, W.UINT), W.BOOL),
                (g.CreateCompatibleDC, (ptr,), ptr), (g.CreateCompatibleBitmap, (ptr, C.c_int, C.c_int), ptr),
                (g.SelectObject, (ptr, ptr), ptr), (g.DeleteObject, (ptr,), W.BOOL), (g.DeleteDC, (ptr,), W.BOOL),
                (g.GetDIBits, (ptr, ptr, W.UINT, W.UINT, ptr, ptr, W.UINT), C.c_int)):
            fn.argtypes, fn.restype = args, res
        hwnd, rect = int(mw.winId()), W.RECT()
        if not u.GetClientRect(hwnd, C.byref(rect)) or rect.right <= 0 or rect.bottom <= 0:
            return None
        w, h = rect.right, rect.bottom
        buf = C.create_string_buffer(w * h * 4)
        head = struct.pack("<IiiHHIIiiII", 40, w, -h, 1, 32, 0, 0, 0, 0, 0, 0)   # top-down 32-bit
        win_dc = u.GetDC(hwnd)
        mem_dc = g.CreateCompatibleDC(win_dc)
        bmp = g.CreateCompatibleBitmap(win_dc, w, h)
        try:
            old = g.SelectObject(mem_dc, bmp)
            drawn = u.PrintWindow(hwnd, mem_dc, 1 | 2)     # PW_CLIENTONLY | PW_RENDERFULLCONTENT
            g.SelectObject(mem_dc, old)
            rows = g.GetDIBits(mem_dc, bmp, 0, h, buf, C.create_string_buffer(head, 64), 0)
        finally:
            g.DeleteObject(bmp)
            g.DeleteDC(mem_dc)
            u.ReleaseDC(hwnd, win_dc)
        raw = buf.raw
        # one flat colour all over = Houdini has not painted this window yet
        if not drawn or rows != h or len({raw[i:i + 3] for i in range(0, len(raw) - 3, 4 * 997)}) < 2:
            return None
        from PySide6 import QtGui as gui  # noqa: PLC0415 — Houdini's own Qt, only in a UI session
        pix = gui.QPixmap.fromImage(gui.QImage(raw, w, h, w * 4, gui.QImage.Format_RGB32).copy())
        if mw.width() > 0:
            pix.setDevicePixelRatio(w / float(mw.width()))
        return pix
    except Exception:  # noqa: BLE001 — a failed call only means the Qt grab is used instead
        return None


def draw_menus(mw, pix):
    """Draw the menus that are open over the Houdini window `mw` into its picture `pix`, in place. A menu is
    a small window of its own, so the picture of `mw` does not have it. Only Houdini's own frameless windows
    that belong to `mw` count (a menu, its submenu, a tooltip): never a dialog or a file chooser.
    Returns how many were drawn."""
    drawn = 0
    try:
        import shiboken6  # noqa: PLC0415
        from PySide6 import QtCore, QtGui, QtWidgets  # noqa: PLC0415 — Houdini's own Qt
        origin, paint = mw.mapToGlobal(mw.rect().topLeft()), None
        for win in QtWidgets.QApplication.topLevelWidgets():
            if not shiboken6.isValid(win):       # Qt still lists a window that Houdini has already deleted
                continue
            owner = win.parentWidget().window() if win.parentWidget() else None
            while owner is not None and owner is not mw and owner.windowFlags() & QtCore.Qt.FramelessWindowHint:
                owner = owner.parentWidget().window() if owner.parentWidget() else None   # submenu -> its menu
            if owner is not mw or not win.isVisible() or not win.windowFlags() & QtCore.Qt.FramelessWindowHint:
                continue
            paint = paint or QtGui.QPainter(pix)
            paint.drawPixmap(win.geometry().topLeft() - origin, window_pixels(win) or win.grab())
            drawn += 1
        if paint is not None:
            paint.end()
    except Exception:  # noqa: BLE001 — the picture without the menu is still right
        pass
    return drawn
