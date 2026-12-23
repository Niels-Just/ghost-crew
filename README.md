# Ghost Crew

A dead pirate hangs from your iTerm2 window, and another keeps an eye on your Mac.
Written in Rust with Core Animation; it uses about two percent of one processor core while nothing moves.

<img src="docs/bosun.gif" width="760" alt="A skeleton pirate hanging from the edge of a terminal window and swinging as the window moves">

**The bosun** holds on to the right edge of the front iTerm2 window. Move the window and he swings, kicks and nearly
loses his grip. Close it, and the window drifts off while he drops; quit iTerm2, and it sinks with him still holding on.

<img src="docs/farewell.gif" width="760" alt="Left: a closed window fades and the pirate falls. Right: the window sinks beneath the waves">

<img src="docs/captain.gif" width="212" align="right" alt="The activity monitor, with a pirate captain peeping over its top edge">

**The Ship's Log** is a small activity monitor on the desktop: processor, memory, disk, network, battery and the
busiest programs, counted the way Activity Monitor counts them. The processor's last few minutes are the sea, and a ship
sails along it. The captain blinks, looks around, dozes off, drums his fingers, and hides when he feels like it.

- Drag it anywhere; it remembers its place.
- Double-click opens Activity Monitor.
- Right-click quits the program.

*"macOS itself"* in the list is everything that belongs to the system. macOS shows other programs only its total.

<br clear="right">

## Install

You need macOS on Apple silicon, [Rust](https://rustup.rs) and iTerm2. Made and tested on macOS 27.

```sh
./install.sh            # build, start now, and start at every login
./install.sh --remove   # take it away again
```

To try it without installing: `cargo run --release -- assets`, with `--no-pirate` or `--no-log` for only one of the two.

It asks for no permissions. It reads the position and size of iTerm2's windows, never their contents, and sends
nothing anywhere.

## How the code is organised

```
src/
  main.rs         starts everything and connects macOS events to it
  app.rs          the program's state, and timers
  theme.rs        colours and shared measurements
  bosun/          the frame and the pirate on the terminal window
    mod.rs          finding the window, following it, drawing
    swing.rs        he is a pendulum: gravity, wind, a slipping grip
    farewell.rs     what happens when the window closes or iTerm2 quits
    art.rs          size of his pictures (generated)
  log/            the Ship's Log
    mod.rs          layout and drawing
    captain.rs      what the captain does, and when
    ship.rs         the ship's course and speed
    controls.rs     text labels and bars that redraw only on change
  system/         readings: processor, memory, network, programs, battery, disk
  mac/            thin wrappers around macOS windows and layers
  snapshot.rs     development only: draws the windows to PNG files
art/              the models, built in Blender from Python
assets/           the finished pictures
```

Motion, acts and arithmetic are kept apart from the drawing, so `cargo test` checks them without opening a window.

Three choices worth knowing about:

- **Following a window.** macOS does not tell one program when another's window moves. The frame is therefore checked
  10 times a second, and 240 times only while the window moves or is held. It aims 18 ms ahead, because what is drawn
  appears a moment late.
- **Closed or minimised?** The public window list cannot tell the two apart. `mac/windows.rs` asks a private macOS
  framework, and if that call ever disappears, the farewell is simply not played.
- **Staying cheap.** Timers stop when nobody can see the result, and layers change only when their content does.

## Changing the art

Needs [Blender](https://www.blender.org) 5 and Pillow (`pip install pillow`).

```sh
blender -b --factory-startup -P art/render.py   # grey renders, into art/raw/
python3 art/colour.py                           # blue pictures, into assets/
```
