#include <X11/Xlib.h>
#include <X11/XKBlib.h>

int main(void) {
    Display *dpy = XOpenDisplay(NULL);
    if (!dpy) return 1;

    Atom name = XInternAtom(dpy, "Scroll Lock", True);
    if (name == None) {
        name = XInternAtom(dpy, "Scroll Lock", False);
    }

    Bool state = False;
    int ndx = -1;
    Bool real = False;
    if (XkbGetNamedIndicator(dpy, name, &ndx, &state, NULL, &real)) {
        Bool new_state = state ? False : True;
        XkbSetNamedIndicator(dpy, name, True, new_state, False, NULL);
        XSync(dpy, False);
    }

    XCloseDisplay(dpy);
    return 0;
}
