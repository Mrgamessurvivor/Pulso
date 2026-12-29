//! Windows UI Automation bridge. Providers read an immutable snapshot. The
//! window thread validates the generation again before applying any request.
#![allow(non_snake_case, non_upper_case_globals)]
use crate::{draw::Act, State};
use std::sync::{Arc, Mutex};
use windows::{
    core::{implement, Error, IUnknown, Interface, Result, HRESULT},
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::{Com::SAFEARRAY, Ole::*, Variant::*},
        UI::{Accessibility::*, WindowsAndMessaging::PostMessageW},
    },
};
pub const ACT: u32 = 0x8000 + 43;
pub const FOCUS: u32 = ACT + 1;
#[derive(Clone)]
struct Item {
    a: Act,
    name: String,
    rect: UiaRect,
}
#[derive(Default)]
struct Tree {
    hwnd: usize,
    version: isize,
    items: Vec<Item>,
    focus: usize,
    title: String,
    rect: UiaRect,
}
static CURRENT: Mutex<Option<Arc<Tree>>> = Mutex::new(None);
fn missing() -> Error {
    Error::from_hresult(HRESULT(UIA_E_ELEMENTNOTAVAILABLE as i32))
}
fn empty() -> Error {
    Error::from_hresult(HRESULT(0))
}
fn current() -> Result<Arc<Tree>> {
    CURRENT
        .lock()
        .map_err(|_| missing())?
        .clone()
        .ok_or_else(missing)
}
fn node(t: &Tree, i: usize) -> IRawElementProviderSimple {
    if i == 0 {
        Root {
            item: Handle {
                index: i,
                version: 0,
            },
        }
        .into()
    } else {
        Child {
            item: Handle {
                index: i,
                version: t.version,
            },
        }
        .into()
    }
}
#[derive(Clone, Copy)]
struct Handle {
    index: usize,
    version: isize,
}
impl Handle {
    fn view(self) -> Result<Arc<Tree>> {
        let t = current()?;
        if self.index > t.items.len() || self.index > 0 && self.version != t.version {
            Err(missing())
        } else {
            Ok(t)
        }
    }
    fn rect(self) -> Result<UiaRect> {
        let t = self.view()?;
        Ok(if self.index == 0 {
            t.rect
        } else {
            t.items[self.index - 1].rect
        })
    }
    fn post(self, msg: u32) -> Result<()> {
        let t = self.view()?;
        unsafe {
            PostMessageW(
                Some(HWND(t.hwnd as _)),
                msg,
                WPARAM(self.index),
                LPARAM(t.version),
            )
        }
    }
    fn navigate(self, dir: NavigateDirection) -> Result<IRawElementProviderFragment> {
        let t = self.view()?;
        let i = self.index;
        let n = t.items.len();
        let j = match dir {
            NavigateDirection_Parent if i > 0 => 0,
            NavigateDirection_FirstChild if i == 0 && n > 0 => 1,
            NavigateDirection_LastChild if i == 0 && n > 0 => n,
            NavigateDirection_NextSibling if i > 0 && i < n => i + 1,
            NavigateDirection_PreviousSibling if i > 1 => i - 1,
            _ => return Err(empty()),
        };
        node(&t, j).cast()
    }
    fn prop(self, p: UIA_PROPERTY_ID) -> Result<VARIANT> {
        let t = self.view()?;
        let root = self.index == 0;
        Ok(match p {
            UIA_NamePropertyId => VARIANT::from(if root {
                t.title.as_str()
            } else {
                t.items[self.index - 1].name.as_str()
            }),
            UIA_ControlTypePropertyId => VARIANT::from(if root {
                UIA_PaneControlTypeId.0
            } else {
                UIA_ButtonControlTypeId.0
            }),
            UIA_IsControlElementPropertyId
            | UIA_IsContentElementPropertyId
            | UIA_IsEnabledPropertyId
            | UIA_IsKeyboardFocusablePropertyId => VARIANT::from(true),
            UIA_HasKeyboardFocusPropertyId => VARIANT::from(self.index == t.focus),
            UIA_IsInvokePatternAvailablePropertyId => VARIANT::from(!root),
            UIA_AutomationIdPropertyId if !root => {
                let (k, z) = t.items[self.index - 1].a;
                VARIANT::from(format!("pulso.{}.{}.{}", k, z, self.index).as_str())
            }
            _ => VARIANT::default(),
        })
    }
}
#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot
)]
struct Root {
    item: Handle,
}
#[implement(
    IRawElementProviderSimple,
    IRawElementProviderFragment,
    IInvokeProvider
)]
struct Child {
    item: Handle,
}
macro_rules! provider {
    ($t:ty) => {
        impl IRawElementProviderSimple_Impl for $t {
            fn ProviderOptions(&self) -> Result<ProviderOptions> {
                Ok(ProviderOptions_ServerSideProvider)
            }
            fn GetPatternProvider(&self, id: UIA_PATTERN_ID) -> Result<IUnknown> {
                if self.item.index > 0 && id == UIA_InvokePatternId {
                    node(self.item.view()?.as_ref(), self.item.index)
                        .cast::<IInvokeProvider>()?
                        .cast()
                } else {
                    Err(empty())
                }
            }
            fn GetPropertyValue(&self, id: UIA_PROPERTY_ID) -> Result<VARIANT> {
                self.item.prop(id)
            }
            fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
                if self.item.index != 0 {
                    return Err(empty());
                }
                unsafe { UiaHostProviderFromHwnd(HWND(self.item.view()?.hwnd as _)) }
            }
        }
        impl IRawElementProviderFragment_Impl for $t {
            fn Navigate(&self, d: NavigateDirection) -> Result<IRawElementProviderFragment> {
                self.item.navigate(d)
            }
            fn GetRuntimeId(&self) -> Result<*mut SAFEARRAY> {
                if self.item.index == 0 {
                    return Ok(std::ptr::null_mut());
                }
                unsafe {
                    let arr = SafeArrayCreateVector(VT_I4, 0, 3);
                    if arr.is_null() {
                        return Err(missing());
                    }
                    for (i, v) in [
                        UiaAppendRuntimeId as i32,
                        self.item.version as i32,
                        self.item.index as i32,
                    ]
                    .iter()
                    .enumerate()
                    {
                        if let Err(e) =
                            SafeArrayPutElement(arr, &(i as i32), (v as *const i32).cast())
                        {
                            let _ = SafeArrayDestroy(arr);
                            return Err(e);
                        }
                    }
                    Ok(arr)
                }
            }
            fn BoundingRectangle(&self) -> Result<UiaRect> {
                self.item.rect()
            }
            fn GetEmbeddedFragmentRoots(&self) -> Result<*mut SAFEARRAY> {
                Ok(std::ptr::null_mut())
            }
            fn SetFocus(&self) -> Result<()> {
                self.item.post(FOCUS)
            }
            fn FragmentRoot(&self) -> Result<IRawElementProviderFragmentRoot> {
                node(self.item.view()?.as_ref(), 0).cast()
            }
        }
    };
}

provider!(Root_Impl);
provider!(Child_Impl);
impl IInvokeProvider_Impl for Child_Impl {
    fn Invoke(&self) -> Result<()> {
        self.item.post(ACT)
    }
}
impl IRawElementProviderFragmentRoot_Impl for Root_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> Result<IRawElementProviderFragment> {
        let t = current()?;
        let i = t.items.iter().rposition(|v| {
            let r = v.rect;
            x >= r.left && y >= r.top && x < r.left + r.width && y < r.top + r.height
        });
        node(&t, i.map_or(0, |j| j + 1)).cast()
    }
    fn GetFocus(&self) -> Result<IRawElementProviderFragment> {
        let t = current()?;
        node(&t, t.focus).cast()
    }
}
pub fn update(s: &State) {
    let hwnd = s.app.window;
    if hwnd.is_null() && !cfg!(test) {
        return;
    }
    let mut origin = windows_sys::Win32::Foundation::POINT::default();
    unsafe {
        windows_sys::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut origin);
    }
    let layout = s.c.layout;
    let bar = unsafe { crate::caption::geometry(hwnd) };
    let offset = crate::caption::height(hwnd);
    let rect = |x: i32, y: i32, w: i32, h: i32| UiaRect {
        left: (x + origin.x) as f64,
        top: (y + origin.y) as f64,
        width: w as f64,
        height: h as f64,
    };
    let mut t = Tree {
        hwnd: hwnd as usize,
        title: s.c.spoken.clone(),
        rect: rect(0, 0, layout.w, layout.h + offset),
        ..Default::default()
    };
    for (i, h) in s.c.hits.iter().enumerate() {
        let name = s.description(i);
        if name.is_empty() {
            continue;
        }
        let x = layout.x(h.x);
        let y = layout.y(h.y);
        t.items.push(Item {
            a: h.a,
            name,
            rect: rect(
                x,
                y + offset,
                layout.x(h.x + h.w) - x,
                layout.y(h.y + h.h) - y,
            ),
        });
        if s.c.focus == i {
            t.focus = t.items.len()
        }
    }
    if let Some(bar) = bar {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let zoom = unsafe { IsZoomed(hwnd) } != 0;
        for (b, (cmd, title)) in bar.buttons.iter().zip([
            (HTMINBUTTON, "Minimizar"),
            (HTMAXBUTTON, if zoom { "Restaurar" } else { "Maximizar" }),
            (HTCLOSE, "Cerrar"),
        ]) {
            t.items.push(Item {
                a: ("caption", cmd as i32),
                name: title.into(),
                rect: rect(b.left, b.top, b.right - b.left, b.bottom - b.top),
            });
        }
    }
    let Ok(mut guard) = CURRENT.lock() else {
        return;
    };
    let mut notify = false;
    t.version = 1;
    if let Some(last) = guard.as_ref() {
        let changed = t.items.len() != last.items.len()
            || t.items
                .iter()
                .zip(&last.items)
                .any(|(a, b)| a.a != b.a || a.name != b.name);
        t.version = last.version.wrapping_add(changed as isize);
        notify = t.focus != 0 && (last.focus != t.focus || changed)
    }
    let t = Arc::new(t);
    *guard = Some(t.clone());
    drop(guard);
    if notify && !cfg!(test) && unsafe { UiaClientsAreListening().as_bool() } {
        unsafe {
            let _ = UiaRaiseAutomationEvent(&node(&t, t.focus), UIA_AutomationFocusChangedEventId);
        }
    }
}
pub fn request(h: usize, w: usize, l: isize) -> Option<isize> {
    if l as i32 != UiaRootObjectId {
        return None;
    }
    let t = current().ok()?;
    Some(unsafe { UiaReturnRawElementProvider(HWND(h as _), WPARAM(w), LPARAM(l), &node(&t, 0)).0 })
}
pub fn dispatch(s: &mut State, w: usize, l: isize, invoke: bool) {
    let Ok(t) = current() else { return };
    if l != t.version || w == 0 {
        return;
    }
    let Some(item) = t.items.get(w - 1) else {
        return;
    };
    if item.a.0 == "caption" {
        if invoke {
            unsafe {
                crate::caption::command(s.app.window, item.a.1 as u32);
            }
        }
        return;
    }
    let Some(i) =
        s.c.hits
            .iter()
            .enumerate()
            .position(|(i, h)| h.a == item.a && s.description(i) == item.name)
    else {
        return;
    };
    if invoke {
        s.act(item.a)
    } else {
        s.c.focus = i;
    }
}
pub fn clear() {
    if let Ok(mut tree) = CURRENT.lock() {
        *tree = None;
    }
}

#[test]
fn route_tree_for_screen_readers() {
    use crate::{
        app::App,
        data,
        draw::{Art, Canvas},
    };
    let mut s = State {
        app: App::new(data::fresh()),
        c: Canvas::screen(1280, 840),
        art: Art::new(),
        down: None,
        tracking: false,
    };
    s.app.readonly = true;
    s.app.go(1);
    s.app.render(&mut s.c, &s.art);
    for i in 0..s.c.hits.len() {
        s.c.focus = i;
        update(&s);
        let t = current().unwrap();
        let token = Handle {
            index: i + 1,
            version: t.version,
        };
        let element = node(&t, i + 1);
        let frag: IRawElementProviderFragment = element.cast().unwrap();
        let role = unsafe { element.GetPropertyValue(UIA_ControlTypePropertyId) }.unwrap();
        let value = unsafe { element.GetPropertyValue(UIA_NamePropertyId) }.unwrap();
        assert_eq!(i32::try_from(&role).unwrap(), UIA_ButtonControlTypeId.0);
        assert_eq!(
            windows_core::BSTR::try_from(&value).unwrap().to_string(),
            s.description(i)
        );
        assert!(unsafe { frag.BoundingRectangle().unwrap().width } > 0.);
        assert_eq!(t.focus, i + 1);
        assert!(element.cast::<IInvokeProvider>().is_ok());
        assert!(token.navigate(NavigateDirection_Parent).is_ok());
    }
    let t = current().unwrap();
    let idx = t.items.iter().position(|v| v.a == ("tools", 0)).unwrap() + 1;
    dispatch(&mut s, idx, t.version, true);
    assert!(s.app.study.panel);
    s.app.render(&mut s.c, &s.art);
    update(&s);
    dispatch(&mut s, idx, t.version, true);
    assert!(
        s.app.study.panel,
        "stale action must not affect the next screen"
    );
    clear();
}
