// Raw Win32 FFI declarations - avoids windows-sys type system entirely.
// All functions are declared with extern "system" (stdcall on x86, sysv on x64).
// Types are primitive aliases matching the Windows SDK.

#![allow(non_camel_case_types)]
#![allow(dead_code)]
// These identifiers mirror the Windows SDK's public struct and field names.
#![allow(non_snake_case)]

pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMENU = isize;
pub type HBRUSH = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HDC = isize;
pub type HMODULE = isize;
pub type HGDIOBJ = isize;
pub type ATOM = u16;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type UINT = u32;
pub type DWORD = u32;
pub type BOOL = i32;

// Window messages
pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_MOVE: u32 = 0x0003;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_NOTIFY: u32 = 0x004E;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_APP: u32 = 0x8000;

// Window styles
pub const WS_OVERLAPPED: u32 = 0x00000000;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_MINIMIZE: u32 = 0x20000000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_DISABLED: u32 = 0x08000000;
pub const WS_CAPTION: u32 = 0x00C00000;
pub const WS_BORDER: u32 = 0x00800000;
pub const WS_DLGFRAME: u32 = 0x00400000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_HSCROLL: u32 = 0x00100000;
pub const WS_SYSMENU: u32 = 0x00080000;
pub const WS_THICKFRAME: u32 = 0x00040000;
pub const WS_GROUP: u32 = 0x00020000;
pub const WS_TABSTOP: u32 = 0x00010000;
pub const WS_MINIMIZEBOX: u32 = 0x00020000;
pub const WS_MAXIMIZEBOX: u32 = 0x00010000;
pub const WS_OVERLAPPEDWINDOW: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

// Extended window styles
pub const WS_EX_DLGMODALFRAME: u32 = 0x00000001;
pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;
pub const WS_EX_WINDOWEDGE: u32 = 0x00000100;
pub const WS_EX_TOOLWINDOW: u32 = 0x00000080;
pub const WS_EX_TOPMOST: u32 = 0x00000008;
pub const WS_EX_ACCEPTFILES: u32 = 0x00000010;

// Button styles
pub const BS_PUSHBUTTON: u32 = 0x00000000;
pub const BS_DEFPUSHBUTTON: u32 = 0x00000001;
pub const BS_CHECKBOX: u32 = 0x00000002;
pub const BS_AUTOCHECKBOX: u32 = 0x00000003;
pub const BS_RADIOBUTTON: u32 = 0x00000004;
pub const BS_3STATE: u32 = 0x00000005;
pub const BS_AUTO3STATE: u32 = 0x00000006;
pub const BS_GROUPBOX: u32 = 0x00000007;
pub const BS_USERBUTTON: u32 = 0x00000008;

// Edit styles
pub const ES_LEFT: u32 = 0x00000000;
pub const ES_CENTER: u32 = 0x00000001;
pub const ES_RIGHT: u32 = 0x00000002;
pub const ES_MULTILINE: u32 = 0x00000004;
pub const ES_UPPERCASE: u32 = 0x00000008;
pub const ES_LOWERCASE: u32 = 0x00000010;
pub const ES_PASSWORD: u32 = 0x00000020;
pub const ES_AUTOVSCROLL: u32 = 0x00000040;
pub const ES_AUTOHSCROLL: u32 = 0x00000080;
pub const ES_NOHIDESEL: u32 = 0x00000100;
pub const ES_OEMCONVERT: u32 = 0x00000400;
pub const ES_READONLY: u32 = 0x00000800;
pub const ES_WANTRETURN: u32 = 0x00001000;

// ComboBox styles
pub const CBS_SIMPLE: u32 = 0x00000001;
pub const CBS_DROPDOWN: u32 = 0x00000002;
pub const CBS_DROPDOWNLIST: u32 = 0x00000003;
pub const CBS_OWNERDRAWFIXED: u32 = 0x00000010;
pub const CBS_OWNERDRAWVARIABLE: u32 = 0x00000020;
pub const CBS_AUTOHSCROLL: u32 = 0x00000040;
pub const CBS_OEMCONVERT: u32 = 0x00000080;
pub const CBS_SORT: u32 = 0x00001000;
pub const CBS_HASSTRINGS: u32 = 0x00002000;
pub const CBS_NOINTEGRALHEIGHT: u32 = 0x00004000;

// Static styles
pub const SS_LEFT: u32 = 0x00000000;
pub const SS_CENTER: u32 = 0x00000001;
pub const SS_RIGHT: u32 = 0x00000002;
pub const SS_ICON: u32 = 0x00000003;
pub const SS_BLACKRECT: u32 = 0x00000004;
pub const SS_GRAYRECT: u32 = 0x00000005;
pub const SS_WHITERECT: u32 = 0x00000006;
pub const SS_BLACKFRAME: u32 = 0x00000007;
pub const SS_GRAYFRAME: u32 = 0x00000008;
pub const SS_WHITEFRAME: u32 = 0x00000009;
pub const SS_USERITEM: u32 = 0x0000000A;
pub const SS_SIMPLE: u32 = 0x0000000B;
pub const SS_LEFTNOWORDWRAP: u32 = 0x0000000C;
pub const SS_OWNERDRAW: u32 = 0x0000000D;
pub const SS_BITMAP: u32 = 0x0000000E;
pub const SS_ENHMETAFILE: u32 = 0x0000000F;
pub const SS_ETCHEDHORZ: u32 = 0x00000010;
pub const SS_ETCHEDVERT: u32 = 0x00000011;
pub const SS_ETCHEDFRAME: u32 = 0x00000012;
pub const SS_TYPEMASK: u32 = 0x0000001F;
pub const SS_REALSIZECONTROL: u32 = 0x00000040;
pub const SS_NOPREFIX: u32 = 0x00000080;
pub const SS_SUNKEN: u32 = 0x00001000;

// ListView styles
pub const LVS_ICON: u32 = 0x00000000;
pub const LVS_REPORT: u32 = 0x00000001;
pub const LVS_SMALLICON: u32 = 0x00000002;
pub const LVS_LIST: u32 = 0x00000003;
pub const LVS_SINGLESEL: u32 = 0x00000004;
pub const LVS_SHOWSELALWAYS: u32 = 0x00000008;
pub const LVS_SORTASCENDING: u32 = 0x00000010;
pub const LVS_SORTDESCENDING: u32 = 0x00000020;
pub const LVS_SHAREIMAGELISTS: u32 = 0x00000040;
pub const LVS_NOLABELWRAP: u32 = 0x00000080;
pub const LVS_AUTOARRANGE: u32 = 0x00000100;
pub const LVS_EDITLABELS: u32 = 0x00002000;
pub const LVS_OWNERDATA: u32 = 0x00001000;
pub const LVS_NOSCROLL: u32 = 0x00002000;
pub const LVS_TYPEMASK: u32 = 0x00000003;
pub const LVS_ALIGNLEFT: u32 = 0x00000800;
pub const LVS_ALIGNTOP: u32 = 0x00000000;
pub const LVS_ALIGNRIGHT: u32 = 0x00001000;
pub const LVS_ALIGNBOTTOM: u32 = 0x00001800;
pub const LVS_ALIGNMASK: u32 = 0x00001800;
pub const LVS_OWNERDRAWFIXED: u32 = 0x00000400;
pub const LVS_NOCOLUMNHEADER: u32 = 0x00004000;
pub const LVS_NOSORTHEADER: u32 = 0x00008000;

// ListView messages
pub const LVM_FIRST: u32 = 0x1000;
pub const LVM_SETBKCOLOR: u32 = LVM_FIRST + 1;
pub const LVM_GETITEMCOUNT: u32 = LVM_FIRST + 4;
pub const LVM_GETITEM: u32 = LVM_FIRST + 5;
pub const LVM_SETITEM: u32 = LVM_FIRST + 6;
pub const LVM_INSERTITEM: u32 = LVM_FIRST + 7;
pub const LVM_DELETEITEM: u32 = LVM_FIRST + 8;
pub const LVM_DELETEALLITEMS: u32 = LVM_FIRST + 9;
pub const LVM_GETCALLBACKMASK: u32 = LVM_FIRST + 11;
pub const LVM_SETCALLBACKMASK: u32 = LVM_FIRST + 12;
pub const LVM_GETITEMA: u32 = LVM_FIRST + 5;
pub const LVM_SETITEMA: u32 = LVM_FIRST + 6;
pub const LVM_INSERTITEMA: u32 = LVM_FIRST + 7;
pub const LVM_GETITEMW: u32 = LVM_FIRST + 75;
pub const LVM_SETITEMW: u32 = LVM_FIRST + 76;
pub const LVM_INSERTITEMW: u32 = LVM_FIRST + 77;
pub const LVM_GETNEXTITEM: u32 = LVM_FIRST + 8;
pub const LVM_FINDITEMA: u32 = LVM_FIRST + 13;
pub const LVM_GETITEMRECT: u32 = LVM_FIRST + 14;
pub const LVM_SETITEMPOSITION: u32 = LVM_FIRST + 15;
pub const LVM_GETITEMPOSITION: u32 = LVM_FIRST + 16;
pub const LVM_HITTEST: u32 = LVM_FIRST + 18;
pub const LVM_ENSUREVISIBLE: u32 = LVM_FIRST + 19;
pub const LVM_SCROLL: u32 = LVM_FIRST + 20;
pub const LVM_REDRAWITEMS: u32 = LVM_FIRST + 21;
pub const LVM_ARRANGE: u32 = LVM_FIRST + 22;
pub const LVM_EDITLABELA: u32 = LVM_FIRST + 29;
pub const LVM_GETEDITCONTROL: u32 = LVM_FIRST + 30;
pub const LVM_GETCOLUMNA: u32 = LVM_FIRST + 25;
pub const LVM_SETCOLUMNA: u32 = LVM_FIRST + 26;
pub const LVM_INSERTCOLUMNA: u32 = LVM_FIRST + 27;
pub const LVM_GETCOLUMNW: u32 = LVM_FIRST + 95;
pub const LVM_SETCOLUMNW: u32 = LVM_FIRST + 96;
pub const LVM_INSERTCOLUMNW: u32 = LVM_FIRST + 97;
pub const LVM_GETITEMSTATE: u32 = LVM_FIRST + 44;
pub const LVM_SETITEMSTATE: u32 = LVM_FIRST + 45;
pub const LVM_SETTEXTCOLOR: u32 = LVM_FIRST + 36;
pub const LVM_SETTEXTBKCOLOR: u32 = LVM_FIRST + 38;
pub const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = LVM_FIRST + 54;
pub const LVS_EX_FULLROWSELECT: u32 = 0x00000020;
pub const LVS_EX_DOUBLEBUFFER: u32 = 0x00010000;

// ListView item flags
pub const LVIF_TEXT: u32 = 0x0001;
pub const LVIF_IMAGE: u32 = 0x0002;
pub const LVIF_PARAM: u32 = 0x0004;
pub const LVIF_STATE: u32 = 0x0008;
pub const LVIF_INDENT: u32 = 0x0010;
pub const LVIF_NORECOMPUTE: u32 = 0x0800;
pub const LVIF_GROUPID: u32 = 0x0100;
pub const LVIF_COLUMNS: u32 = 0x2000;

// ListView item states
pub const LVIS_FOCUSED: u32 = 0x0001;
pub const LVIS_SELECTED: u32 = 0x0002;
pub const LVIS_CUT: u32 = 0x0004;
pub const LVIS_DROPHILITED: u32 = 0x0008;
pub const LVIS_OVERLAYMASK: u32 = 0x0F00;
pub const LVIS_STATEIMAGEMASK: u32 = 0xF000;

// Column flags
pub const LVCF_FMT: u32 = 0x0001;
pub const LVCF_WIDTH: u32 = 0x0002;
pub const LVCF_TEXT: u32 = 0x0004;
pub const LVCF_SUBITEM: u32 = 0x0008;
pub const LVCF_IMAGE: u32 = 0x0010;
pub const LVCF_ORDER: u32 = 0x0020;

// Column format
pub const LVCFMT_LEFT: u32 = 0x0000;
pub const LVCFMT_RIGHT: u32 = 0x0001;
pub const LVCFMT_CENTER: u32 = 0x0002;
pub const LVCFMT_JUSTIFYMASK: u32 = 0x0003;

// ListView notification codes
pub const LVN_FIRST: i32 = -100;
pub const LVN_ITEMCHANGED: i32 = LVN_FIRST - 1;
pub const LVN_ITEMCHANGING: i32 = LVN_FIRST - 2;
pub const LVN_INSERTITEM: i32 = LVN_FIRST - 3;
pub const LVN_DELETEITEM: i32 = LVN_FIRST - 4;
pub const LVN_DELETEALLITEMS: i32 = LVN_FIRST - 5;
pub const LVN_BEGINLABELEDITA: i32 = LVN_FIRST - 75;
pub const LVN_ENDLABELEDITA: i32 = LVN_FIRST - 76;
pub const LVN_BEGINLABELEDITW: i32 = LVN_FIRST - 77;
pub const LVN_ENDLABELEDITW: i32 = LVN_FIRST - 78;

// Notify codes
pub const NM_FIRST: i32 = 0;
pub const NM_CLICK: i32 = NM_FIRST - 2;
pub const NM_DBLCLK: i32 = NM_FIRST - 3;
pub const NM_RETURN: i32 = NM_FIRST - 4;
pub const NM_RCLICK: i32 = NM_FIRST - 5;
pub const NM_RDBLCLK: i32 = NM_FIRST - 6;
pub const NM_FOCUS: i32 = NM_FIRST - 8;
pub const NM_KILLFOCUS: i32 = NM_FIRST - 9;

// Custom messages
pub const WM_CMD_STATUS: u32 = WM_APP + 1;
pub const WM_CMD_KEYPRESS: u32 = WM_APP + 10;
pub const WM_CMD_COMMAND: u32 = WM_APP + 20;

// Window class
pub const WC_DIALOG: &str = "#32770";
pub const WC_LISTVIEW: &str = "SysListView32";

// ShowWindow commands
pub const BN_CLICKED: u16 = 0;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWMINIMIZED: i32 = 2;
pub const SW_SHOWMAXIMIZED: i32 = 3;
pub const SW_SHOWNOACTIVATE: i32 = 4;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_SHOWMINNOACTIVE: i32 = 7;
pub const SW_SHOWNA: i32 = 8;
pub const SW_RESTORE: i32 = 9;
pub const SW_SHOWDEFAULT: i32 = 10;
pub const SW_FORCEMINIMIZE: i32 = 11;

// SetWindowPos flags
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOREDRAW: u32 = 0x0008;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SWP_HIDEWINDOW: u32 = 0x0080;
pub const SWP_NOOWNERZORDER: u32 = 0x0200;
pub const SWP_NOSENDCHANGING: u32 = 0x0400;

// Special window handles
pub const HWND_TOP: isize = 0;
pub const HWND_BOTTOM: isize = 1;
pub const HWND_TOPMOST: isize = -1;
pub const HWND_NOTOPMOST: isize = -2;
pub const HWND_MESSAGE: isize = -3;

// WM_SETICON / icon types
pub const WM_SETICON: UINT = 0x0080;
pub const ICON_SMALL: usize = 0;
pub const ICON_BIG: usize = 1;
pub const IMAGE_ICON: UINT = 1;
pub const LR_DEFAULTSIZE: UINT = 0x00000040;
pub const LR_SHARED: UINT = 0x00008000;

// Window long indices
pub const GWL_WNDPROC: i32 = -4;
pub const GWL_HINSTANCE: i32 = -6;
pub const GWL_HWNDPARENT: i32 = -8;
pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const GWL_USERDATA: i32 = -21;

// ComboBox messages
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CB_SETEDITSEL: u32 = 0x0144;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_DELETESTRING: u32 = 0x0146;

// Edit messages
pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_GETSEL: u32 = 0x00B0;

// Window class atom
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;

// Stock objects
pub const WHITE_BRUSH: isize = 0;
pub const LTGRAY_BRUSH: isize = 1;
pub const GRAY_BRUSH: isize = 2;
pub const DKGRAY_BRUSH: isize = 3;
pub const BLACK_BRUSH: isize = 4;

// Standard cursors and icons
pub const IDC_ARROW: isize = 32512;
pub const IDC_IBEAM: isize = 32513;
pub const IDC_WAIT: isize = 32514;
pub const IDC_CROSS: isize = 32515;
pub const IDC_UPARROW: isize = 32516;
pub const IDC_SIZE: isize = 32640;
pub const IDC_ICON: isize = 32641;
pub const IDC_SIZENWSE: isize = 32642;
pub const IDC_SIZENESW: isize = 32643;
pub const IDC_SIZEWE: isize = 32644;
pub const IDC_SIZENS: isize = 32645;
pub const IDC_SIZEALL: isize = 32646;
pub const IDC_NO: isize = 32648;
pub const IDC_HAND: isize = 32649;
pub const IDC_APPSTARTING: isize = 32650;
pub const IDI_APPLICATION: isize = 32512;
pub const IDI_HAND: isize = 32513;
pub const IDI_QUESTION: isize = 32514;
pub const IDI_EXCLAMATION: isize = 32515;
pub const IDI_ASTERISK: isize = 32516;

// MessageBox flags
pub const MB_OK: u32 = 0x00000000;
pub const MB_OKCANCEL: u32 = 0x00000001;
pub const MB_ABORTRETRYIGNORE: u32 = 0x00000002;
pub const MB_YESNOCANCEL: u32 = 0x00000003;
pub const MB_YESNO: u32 = 0x00000004;
pub const MB_RETRYCANCEL: u32 = 0x00000005;
pub const MB_ICONHAND: u32 = 0x00000010;
pub const MB_ICONQUESTION: u32 = 0x00000020;
pub const MB_ICONEXCLAMATION: u32 = 0x00000030;
pub const MB_ICONASTERISK: u32 = 0x00000040;
pub const MB_USERICON: u32 = 0x00000080;
pub const MB_ICONWARNING: u32 = MB_ICONEXCLAMATION;
pub const MB_ICONERROR: u32 = MB_ICONHAND;
pub const MB_ICONINFORMATION: u32 = MB_ICONASTERISK;
pub const MB_ICONSTOP: u32 = MB_ICONHAND;
pub const MB_DEFBUTTON1: u32 = 0x00000000;
pub const MB_DEFBUTTON2: u32 = 0x00000100;
pub const MB_DEFBUTTON3: u32 = 0x00000200;
pub const MB_DEFBUTTON4: u32 = 0x00000300;

// MessageBox return values
pub const IDOK: isize = 1;
pub const IDCANCEL: isize = 2;
pub const IDABORT: isize = 3;
pub const IDRETRY: isize = 4;
pub const IDIGNORE: isize = 5;
pub const IDYES: isize = 6;
pub const IDNO: isize = 7;

// Virtual key codes
pub const VK_LBUTTON: u16 = 0x01;
pub const VK_RBUTTON: u16 = 0x02;
pub const VK_CANCEL: u16 = 0x03;
pub const VK_MBUTTON: u16 = 0x04;
pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_CLEAR: u16 = 0x0C;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_PAUSE: u16 = 0x13;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21;
pub const VK_NEXT: u16 = 0x22;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_SELECT: u16 = 0x29;
pub const VK_PRINT: u16 = 0x2A;
pub const VK_EXECUTE: u16 = 0x2B;
pub const VK_SNAPSHOT: u16 = 0x2C;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_DELETE: u16 = 0x2E;
pub const VK_HELP: u16 = 0x2F;
pub const VK_NUMPAD0: u16 = 0x60;

// Windows hooks
pub const WH_CALLWNDPROC: i32 = 4;

// Dialog box command IDs
pub const IDOK_BUTTON: u16 = 1;
pub const IDCANCEL_BUTTON: u16 = 2;

// Window styles for CreateWindowEx
pub const DS_MODALFRAME: u32 = 0x00000001;

// GetWindow constants
pub const GW_HWNDFIRST: u32 = 0;
pub const GW_HWNDLAST: u32 = 1;
pub const GW_HWNDNEXT: u32 = 2;
pub const GW_HWNDPREV: u32 = 3;
pub const GW_OWNER: u32 = 4;
pub const GW_ENABLEDPOPUP: u32 = 6;

// GetWindowLongPtr indices (x64)
pub const GWLP_WNDPROC: isize = -4;
pub const GWLP_HINSTANCE: isize = -6;
pub const GWLP_HWNDPARENT: isize = -8;
pub const GWLP_USERDATA: isize = -21;

// Bitmap constants
pub const IMAGE_BITMAP: u32 = 0;

// SendMessage timeout
pub const SMTO_NORMAL: u32 = 0x0000;

// Key state
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_SCANCODE: u32 = 0x0008;
pub const INPUT_KEYBOARD: u32 = 1;

// MessageBox
pub const MB_ICONMASK: u32 = 0x000000F0;
pub const ICC_LISTVIEW_CLASSES: DWORD = 0x00000001;

#[repr(C)]
pub struct INITCOMMONCONTROLSEX {
    pub dwSize: DWORD,
    pub dwICC: DWORD,
}

#[link(name = "comctl32")]
extern "system" {
    pub fn InitCommonControlsEx(picci: *const INITCOMMONCONTROLSEX) -> BOOL;
}

#[inline]
pub fn LOWORD(l: isize) -> u16 {
    (l & 0xFFFF) as u16
}

#[inline]
pub fn HIWORD(l: isize) -> u16 {
    ((l >> 16) & 0xFFFF) as u16
}

// --- Structs ---

#[repr(C)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt: POINT,
}

#[repr(C)]
pub struct CREATESTRUCTW {
    pub lpCreateParams: *mut std::ffi::c_void,
    pub hInstance: HINSTANCE,
    pub hMenu: HMENU,
    pub hwndParent: HWND,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: LONG,
    pub lpszName: *const u16,
    pub lpszClass: *const u16,
    pub dwExStyle: DWORD,
}

pub type LONG = i32;

#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct NMHDR {
    pub hwndFrom: HWND,
    pub idFrom: UINT_PTR,
    pub code: i32,
}

#[repr(C)]
pub struct NMLVCUSTOMDRAW {
    pub hdr: NMHDR,
    pub dwDrawStage: DWORD,
    pub hdc: HDC,
    pub rc: RECT,
    pub dwItemSpec: usize,
    pub uItemState: UINT,
    pub lItemlParam: LPARAM,
    pub clrText: DWORD,
    pub clrTextBk: DWORD,
    pub iSubItem: i32,
}

pub type UINT_PTR = usize;

#[repr(C)]
pub struct LVCOLUMNA {
    pub mask: UINT,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: *mut i8,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct LVCOLUMNW {
    pub mask: UINT,
    pub fmt: i32,
    pub cx: i32,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iSubItem: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct LVITEMA {
    pub mask: UINT,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: UINT,
    pub stateMask: UINT,
    pub pszText: *mut i8,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct LVITEMW {
    pub mask: UINT,
    pub iItem: i32,
    pub iSubItem: i32,
    pub state: UINT,
    pub stateMask: UINT,
    pub pszText: *mut u16,
    pub cchTextMax: i32,
    pub iImage: i32,
    pub lParam: LPARAM,
}

#[repr(C)]
pub struct NMLISTVIEW {
    pub hdr: NMHDR,
    pub iItem: i32,
    pub iSubItem: i32,
    pub uNewState: UINT,
    pub uOldState: UINT,
    pub uChanged: UINT,
    pub ptAction: POINT,
    pub lParam: LPARAM,
}

// INPUT struct for SendInput
#[repr(C)]
pub struct INPUT {
    pub r#type: DWORD,
    pub Anonymous: INPUT_0,
}

#[repr(C)]
pub union INPUT_0 {
    pub mi: std::mem::ManuallyDrop<MOUSEINPUT>,
    pub ki: std::mem::ManuallyDrop<KEYBDINPUT>,
    pub hi: std::mem::ManuallyDrop<HARDWAREINPUT>,
}

#[repr(C)]
pub struct MOUSEINPUT {
    pub dx: LONG,
    pub dy: LONG,
    pub mouseData: DWORD,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct HARDWAREINPUT {
    pub uMsg: u32,
    pub wParamL: u16,
    pub wParamH: u16,
}

// --- Function declarations ---

#[link(name = "user32")]
extern "system" {
    pub fn DefWindowProcW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn RegisterClassW(wndclass: *const WNDCLASSW) -> ATOM;
    pub fn UnregisterClassW(lpszClassName: *const u16, hInstance: HINSTANCE) -> BOOL;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut std::ffi::c_void,
    ) -> HWND;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn ShowWindowAsync(hwnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hwnd: HWND) -> BOOL;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, nWidth: i32, nHeight: i32, bRepaint: BOOL) -> BOOL;
    pub fn SetWindowPos(
        hwnd: HWND,
        hWndInsertAfter: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowLongPtrW(hwnd: HWND, nIndex: i32) -> isize;
    pub fn SetWindowLongPtrW(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetMessageW(lpMsg: *mut MSG, hwnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT) -> BOOL;
    pub fn PeekMessageW(lpMsg: *mut MSG, hwnd: HWND, wMsgFilterMin: UINT, wMsgFilterMax: UINT, wRemoveMsg: UINT) -> BOOL;
    pub fn PostThreadMessageW(idThread: DWORD, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetForegroundWindow() -> HWND;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn BringWindowToTop(hwnd: HWND) -> BOOL;
    pub fn IsWindow(hwnd: HWND) -> BOOL;
    pub fn IsWindowVisible(hwnd: HWND) -> BOOL;
    pub fn IsIconic(hwnd: HWND) -> BOOL;
    pub fn GetTopWindow(hwnd: HWND) -> HWND;
    pub fn GetWindow(hwnd: HWND, uCmd: u32) -> HWND;
    pub fn GetWindowTextW(hwnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetClassNameW(hwnd: HWND, lpClassName: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowThreadProcessId(hwnd: HWND, lpdwProcessId: *mut u32) -> u32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadImageW(hInstance: HINSTANCE, name: *const u16, r#type: UINT, cx: i32, cy: i32, fuLoad: UINT) -> isize;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn GetStockObject(r#fn: i32) -> HGDIOBJ;
    pub fn RegisterHotKey(hwnd: HWND, id: i32, fsModifiers: UINT, vk: UINT) -> BOOL;
    pub fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    pub fn OpenClipboard(hwndNewOwner: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: UINT, hMem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    pub fn GlobalAlloc(uFlags: UINT, dwBytes: usize) -> *mut std::ffi::c_void;
    pub fn GlobalFree(hMem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    pub fn GlobalLock(hMem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    pub fn GlobalUnlock(hMem: *mut std::ffi::c_void) -> BOOL;
    pub fn AttachThreadInput(idAttach: DWORD, idAttachTo: DWORD, fAttach: BOOL) -> BOOL;
    pub fn SwitchToThisWindow(hwnd: HWND, fUnknown: BOOL);
    pub fn SetTimer(hwnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *mut std::ffi::c_void) -> usize;
    pub fn KillTimer(hwnd: HWND, nIDEvent: usize) -> BOOL;
    pub fn MessageBoxW(hwnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> i32;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const i8,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
    pub fn IsDialogMessageW(hwnd: HWND, lpMsg: *mut MSG) -> BOOL;
    pub fn SetPropW(hwnd: HWND, lpString: *const u16, hData: isize) -> BOOL;
    pub fn GetPropW(hwnd: HWND, lpString: *const u16) -> isize;
    pub fn RemovePropW(hwnd: HWND, lpString: *const u16) -> isize;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn SendInput(cInputs: UINT, pInputs: *const INPUT, cbSize: i32) -> UINT;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateMutexW(lpMutexAttributes: *mut std::ffi::c_void, bInitialOwner: BOOL, lpName: *const u16) -> isize;
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    pub fn GetCurrentProcessId() -> DWORD;
    pub fn GetCurrentThreadId() -> DWORD;
    pub fn GetLastError() -> DWORD;
}

#[link(name = "user32")]
extern "system" {
    pub fn SetWindowTextW(hwnd: HWND, lpString: *const u16) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateSolidBrush(crColor: DWORD) -> HBRUSH;
}
