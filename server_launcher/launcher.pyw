"""The Solvane server in a window: name it, choose how it plays, press Start.
Open it with start-server.bat (or `python launcher.pyw`). Needs Python 3.9 or
newer and nothing else. What the server is told and what it answers is in
`server.py`; the settings on offer are data, in `choices.json`."""
import os
import subprocess
import sys
import tkinter as tk
from tkinter import messagebox

import server
from server import CHOICES, HERE, Server, Trouble

BG, PANEL, LINE = "#08121e", "#0f1e2f", "#24405c"
GOLD, TEXT, DIM = "#e9c78b", "#eee6d7", "#93a5b8"
PICKED, HOVER = "#21405f", "#172c43"
OFF = "#4d6a88"
GREEN, AMBER, RED = "#7fd6a0", "#f0b75a", "#f08a7a"
WIDTH, HEIGHT, MARGIN = 880, 720, 36
SIZES = (100, 125, 150, 175, 200)


def windows_look():
    """Sharp text on big screens, and an icon of its own in the taskbar."""
    if os.name != "nt":
        return
    import ctypes
    ctypes.windll.shcore.SetProcessDpiAwareness(1)
    ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("Solvane.Server")


def game_fonts(game):
    """The game's own lettering, for this window only. Without a game to take
    it from (or not on Windows) the system's fonts do."""
    if os.name == "nt" and game:
        import ctypes
        for base in game.parents:
            fonts = base / "game" / "ui" / "fonts"
            if fonts.is_dir():
                for name in ("Cinzel-Medium.ttf", "AlegreyaSans-Regular.ttf", "AlegreyaSans-Bold.ttf"):
                    ctypes.windll.gdi32.AddFontResourceExW(str(fonts / name), 0x10, 0)
                break


class Steps(tk.Canvas):
    """A row of steps of which one is chosen, with what it means below."""

    def __init__(self, parent, app, setting, value):
        self.app, self.setting, self.on, self.hover = app, setting, True, None
        self.values = [c["value"] for c in setting["choices"]]
        self.at = self.values.index(value)
        self.w, self.h = app.px(WIDTH - 2 * MARGIN), app.px(38)
        super().__init__(parent, width=self.w, height=self.h, bg=BG, highlightthickness=0, takefocus=1, cursor="hand2")
        self.meaning = tk.Label(parent, bg=BG, fg=DIM, font=app.body, anchor="w")
        self.bind("<Button-1>", lambda e: (self.focus_set(), self.pick(self.cell(e.x))))
        self.bind("<Motion>", lambda e: self.look(self.cell(e.x)))
        self.bind("<Leave>", lambda e: self.look(None))
        self.bind("<Left>", lambda e: self.pick(self.at - 1))
        self.bind("<Right>", lambda e: self.pick(self.at + 1))
        self.bind("<FocusIn>", lambda e: self.draw())
        self.bind("<FocusOut>", lambda e: self.draw())
        self.draw()

    @property
    def value(self):
        return self.values[self.at]

    def cell(self, x):
        return max(0, min(len(self.values) - 1, int(x * len(self.values) / self.w)))

    def pick(self, i):
        if self.on and 0 <= i < len(self.values):
            self.at = i
            self.draw()

    def look(self, i):
        if i != self.hover:
            self.hover = i
            self.draw()

    def enable(self, on):
        self.on = on
        self.config(cursor="hand2" if on else "arrow", takefocus=1 if on else 0)
        self.draw()

    def draw(self):
        self.delete("all")
        n, gap = len(self.values), self.app.px(6)
        wide = (self.w - gap * (n - 1)) / n
        focused = self.on and self.focus_get() is self
        for i, c in enumerate(self.setting["choices"]):
            x, chosen = i * (wide + gap), i == self.at
            fill = PICKED if chosen else HOVER if self.on and i == self.hover else PANEL
            edge = (GOLD if self.on else DIM) if chosen else LINE
            self.create_rectangle(x + 1, 1, x + wide - 1, self.h - 2, fill=fill, outline=edge,
                                  width=self.app.px(2 if chosen and focused else 1))
            colour = (GOLD if chosen else TEXT) if self.on else (TEXT if chosen else OFF)
            self.create_text(x + wide / 2, self.h / 2, text=c["label"], fill=colour, font=self.app.strong)
        shown = self.hover if self.on and self.hover is not None else self.at
        self.meaning.config(text=self.setting["choices"][shown]["text"])


class Button(tk.Label):
    """A flat button in the window's own colours."""

    def __init__(self, parent, app, text, act, *, loud=False):
        super().__init__(parent, text=text, font=app.strong, cursor="hand2", takefocus=1, highlightthickness=app.px(1),
                         padx=app.px(26 if loud else 14), pady=app.px(9 if loud else 5))
        self.act, self.on = act, True
        self.plain = (GOLD, "#1a1408", "#f6dcaa") if loud else (PANEL, TEXT, HOVER)
        self.config(highlightbackground=GOLD if loud else LINE, highlightcolor=TEXT)
        self.bind("<Button-1>", lambda e: self.press())
        self.bind("<Return>", lambda e: self.press())
        self.bind("<space>", lambda e: self.press())
        self.bind("<Enter>", lambda e: self.on and self.config(bg=self.plain[2]))
        self.bind("<Leave>", lambda e: self.show())
        self.show()

    def press(self):
        if self.on:
            self.act()

    def show(self, text=None, on=None):
        self.on = self.on if on is None else on
        if text:
            self.config(text=text)
        self.config(bg=self.plain[0] if self.on else PANEL, fg=self.plain[1] if self.on else DIM,
                    cursor="hand2" if self.on else "arrow")


class Window:
    def __init__(self, root, settings_path):
        self.root, self.path = root, settings_path
        self.server, self.closing, self.note = None, False, ""
        try:
            self.game = server.find_game()
        except Trouble as e:
            self.game, self.note = None, str(e)
        try:
            kept = server.load_settings(settings_path)
        except Trouble as e:
            kept, self.note = server.default_settings(), self.note or str(e)
        # As big as Windows is set to, but never taller than the screen (title bar and taskbar kept
        # free), in the sizes there is a banner for (tools/server_banner.py). Below 100 only on tiny screens.
        fits = min(root.winfo_fpixels("1i") / 96, (root.winfo_screenheight() - 100) / HEIGHT)
        self.size = max((s for s in SIZES if s <= fits * 100 + 1), default=SIZES[0])
        self.scale = min(self.size / 100, fits)
        game_fonts(self.game)
        from tkinter import font
        have = set(font.families())
        body = next((f for f in ("Alegreya Sans", "Segoe UI") if f in have), "TkDefaultFont")
        head = next((f for f in ("Cinzel Medium", "Cinzel", "Georgia") if f in have), body)
        # Negative sizes are pixels, so the window keeps its proportions on every screen.
        self.body, self.strong = (body, -self.px(17)), (body, -self.px(18), "bold")
        self.head, self.big = (head, -self.px(17)), (head, -self.px(20))
        self.build(kept)
        self.refresh()
        # In the middle, so its lower edge never lies behind the taskbar.
        root.update_idletasks()
        root.geometry(f"+{(root.winfo_screenwidth() - root.winfo_reqwidth()) // 2}"
                      f"+{max(0, (root.winfo_screenheight() - root.winfo_reqheight() - self.px(70)) // 2)}")

    def px(self, n):
        return round(n * self.scale)

    def build(self, kept):
        root = self.root
        root.title("Solvane server")
        root.configure(bg=BG)
        root.resizable(False, False)
        root.protocol("WM_DELETE_WINDOW", self.close)
        self.icon = tk.PhotoImage(file=str(HERE / "icon.png"))
        root.iconphoto(True, self.icon)
        self.banner = tk.PhotoImage(file=str(HERE / f"banner_{self.size}.png"))
        top = tk.Canvas(root, width=self.px(WIDTH), height=self.banner.height(), bg=BG, highlightthickness=0)
        top.create_image(self.px(WIDTH) // 2, 0, image=self.banner, anchor="n")
        top.pack()

        self.body_frame = tk.Frame(root, bg=BG)
        self.body_frame.pack(fill="both", expand=True, padx=self.px(MARGIN))
        self.options = tk.Frame(self.body_frame, bg=BG)
        self.options.pack(fill="both")
        row = tk.Frame(self.options, bg=BG)
        row.pack(fill="x")
        self.name = self.entry(row, "The server's name, as friends will see it", kept["name"], 34)
        self.name.master.pack(side="left", fill="x", expand=True, padx=(0, self.px(18)))
        self.port = self.entry(row, "Port (UDP)", str(kept["port"]), 8)
        self.port.master.pack(side="right")
        self.steps = []
        for s in CHOICES:
            tk.Label(self.options, text=s["title"], bg=BG, fg=GOLD, font=self.head, anchor="w").pack(fill="x", pady=(self.px(12), self.px(4)))
            steps = Steps(self.options, self, s, kept[s["option"]])
            steps.pack()
            steps.meaning.pack(fill="x", pady=(self.px(2), 0))
            self.steps.append(steps)

        self.details = tk.Text(self.body_frame, bg=PANEL, fg=TEXT, font=("Consolas" if os.name == "nt" else "DejaVu Sans Mono", -self.px(13)),
                               relief="flat", highlightthickness=1, highlightbackground=LINE, wrap="word", state="disabled",
                               padx=self.px(10), pady=self.px(8), height=1, width=1)

        foot = tk.Frame(root, bg=PANEL)
        foot.pack(fill="x", pady=(self.px(16), 0))
        inner = tk.Frame(foot, bg=PANEL)
        inner.pack(fill="x", padx=self.px(MARGIN), pady=self.px(14))
        buttons = tk.Frame(inner, bg=PANEL)
        buttons.pack(side="right", anchor="n")
        self.go = Button(buttons, self, "Start", self.start_or_stop, loud=True)
        self.go.pack(side="right")
        self.more = Button(buttons, self, "Details", self.toggle_details)
        self.more.pack(side="right", padx=self.px(10))
        said = tk.Frame(inner, bg=PANEL)
        said.pack(side="left", fill="x", expand=True)
        self.state = tk.Label(said, bg=PANEL, font=self.big, anchor="w")
        self.state.pack(fill="x")
        # Always three lines high, so the window does not jump.
        self.hint = tk.Label(said, bg=PANEL, fg=TEXT, font=self.body, anchor="nw", justify="left", height=3,
                             wraplength=self.px(WIDTH - 2 * MARGIN - 270))
        self.hint.pack(fill="x")

    def entry(self, parent, title, text, width):
        box = tk.Frame(parent, bg=BG)
        tk.Label(box, text=title, bg=BG, fg=GOLD, font=self.head, anchor="w").pack(fill="x", pady=(0, self.px(4)))
        # The entry's own flat border is its inner margin.
        e = tk.Entry(box, width=width, font=self.strong, bg=PANEL, fg=TEXT, insertbackground=GOLD, relief="flat", bd=self.px(7),
                     disabledbackground=BG, disabledforeground=DIM, highlightthickness=1, highlightbackground=LINE, highlightcolor=GOLD)
        e.insert(0, text)
        e.pack(fill="x")
        return e

    def settings(self):
        return {"name": self.name.get().strip(), "port": server.check_port(self.port.get()),
                **{s.setting["option"]: s.value for s in self.steps}}

    # What the buttons do.

    def start_or_stop(self):
        if self.server and self.server.running:
            self.server.stop()
        else:
            self.start()
        self.refresh()

    def start(self):
        self.note = ""
        try:
            self.game = server.find_game()
            chosen = self.settings()
            cmd = server.command(self.game, chosen)
            server.save_settings(self.path, chosen)
            self.server = Server(cmd)
        except (Trouble, OSError) as e:
            self.note = str(e)
            return
        self.details.config(state="normal")
        self.details.delete("1.0", "end")
        self.details.config(state="disabled")
        self.root.after(100, self.watch)

    def watch(self):
        new = self.server.poll()
        if new:
            at_end = self.details.yview()[1] > 0.999
            self.details.config(state="normal")
            self.details.insert("end", "\n".join(new) + "\n")
            self.details.config(state="disabled")
            if at_end:
                self.details.see("end")
        self.refresh()
        if self.server.running:
            self.root.after(100, self.watch)
        elif self.closing:
            self.root.destroy()

    def toggle_details(self):
        if self.details.winfo_manager():
            self.details.place_forget()
            self.more.show("Details")
        else:
            self.details.place(x=0, y=0, relwidth=1, relheight=1)
            self.details.lift()
            self.more.show("Settings")

    def close(self):
        if not (self.server and self.server.running):
            self.root.destroy()
        elif self.server.state == "stopping" and self.closing:
            if messagebox.askyesno("Solvane server", "The server is still saving the world.\n\nClose it by force? "
                                   "What happened since the last save would be lost.", icon="warning", default="no"):
                self.server.kill()
        elif messagebox.askyesno("Solvane server", "Close the server?\n\nThe world is saved, and everyone in it leaves."):
            self.closing = True
            self.server.stop()
            self.refresh()

    # What the window shows.

    def refresh(self):
        s = self.server
        busy = bool(s and s.running)
        for steps in self.steps:
            if steps.on == busy:
                steps.enable(not busy)
        for e in (self.name, self.port):
            e.config(state="disabled" if busy else "normal")
        title, colour, hint = self.says()
        self.state.config(text=title, fg=colour)
        self.hint.config(text=hint)
        stopping = bool(s and s.state == "stopping")
        self.go.show("Stop" if busy else "Start", on=not stopping)

    def says(self):
        s = self.server
        if self.note:
            return "Not running", AMBER, self.note
        if s is None:
            return "Not running", TEXT, "Choose how your world plays, then press Start.\nThe world is kept from one time to the next."
        # One line each; Details has them whole.
        problems = "\n".join(p if len(p) <= 78 else p[:77].rstrip(" :,.(") + "…" for p in s.problems[-2:])
        if s.state == "starting":
            return "Building the world...", AMBER, "This takes a minute or so."
        if s.state == "stopping":
            return "Stopping...", AMBER, "The world is being saved."
        if s.state == "stopped":
            return "Stopped", TEXT, problems or "The world is saved. Press Start to open it again."
        if s.state == "failed":
            return "The server stopped by itself", RED, s.why_failed()
        who = ", ".join(s.players) if s.players else "nobody yet"
        if problems:
            return "Open, with a problem", AMBER, f"{problems}\nPlaying now: {who}"
        if not s.listed:
            return "Opening...", AMBER, "Putting the server on the list of open games."
        return "Open", GREEN, f"Playing now: {who}\nTo join: in the game press Escape, then Join game.\n" \
                              f"Everyone needs the same version of Solvane ({s.version})."


def main():
    windows_look()
    root = tk.Tk()
    path = server.settings_file()
    held = server.lock(path.with_name("server-launcher.lock"))
    if held is None:
        root.withdraw()
        messagebox.showinfo("Solvane server", "The server window is already open.")
        return
    Window(root, path)
    root.mainloop()


def tell_crash(kind, error, trace):
    """There is no terminal to read an error in: show it."""
    import traceback
    messagebox.showerror("Solvane server", "The server window has a fault. Please send this to the makers of Solvane:\n\n"
                         + "".join(traceback.format_exception(kind, error, trace))[-1500:])


if __name__ == "__main__":
    if sys.argv[1:] == ["--detach"]:
        # From the .bat: go on in a process of its own without a console, so the black window can close.
        subprocess.Popen([sys.executable, os.path.abspath(__file__)], creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
    else:
        tk.Tk.report_callback_exception = lambda self, *error: tell_crash(*error)
        try:
            main()
        except Exception:
            tell_crash(*sys.exc_info())
            raise
