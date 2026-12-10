# Display Case

Your screen becomes the glass front of a deep display case with a mechanical
watch inside. Move your head and the view shifts as if the screen were a real
window, so you can look around the sides of the watch. The watch keeps your
local time: the balance wheel swings, the gears turn and the small seconds hand
steps five times a second.

## Try it

Open `index.html` from the published page (or serve this folder, see below).

- **Drag** the glass with a mouse, trackpad or finger to look around.
  Arrow keys work too; double-click (or press `c`) to center again.
- **[ Use camera to look around ]** follows your face with the webcam, so you
  only need to move your head. Sit about an arm's length away with some light
  on your face. The browser asks for permission only after you press it.
- **[ Use tilt ]** (phones) tilts the view with the phone.
- **[ TURN IT OVER ]** slowly turns the watch to show its see-through caseback:
  the balance wheel swings and the gears turn behind a window. Press it again
  to turn back to the dial. Dragging and the camera work in both views.

Video stays on your device. Frames are read in the page and thrown away;
nothing is uploaded and the page makes no network calls besides loading its
own files.

## How it works

- `src/` (Rust, compiled to WebAssembly) builds the whole scene every frame:
  the watch movement and its timing, the case, the lighting, and the off-axis
  "window" projection for your eye position. It also finds your face in camera
  frames (a port of the pico face finder).
- `app.js` is the page glue: time, input, camera frames, and drawing the
  triangles with WebGL.
- `assets/facefinder` is the face model used by the face finder.

## Run locally

    python3 -m http.server 8000
    # then open http://localhost:8000

The camera needs `localhost` or `https`.

## Rebuild

Needs Rust and the WebAssembly target:

    rustup target add wasm32-unknown-unknown
    ./build.sh

This runs the tests and writes `display_case.wasm`, which is committed so the
page works without a build step.

## Credits

The face model and the detection method come from pico by Nenad Markus
(MIT license, see `assets/facefinder-LICENSE.txt`).

## License

MIT, see `LICENSE`.
