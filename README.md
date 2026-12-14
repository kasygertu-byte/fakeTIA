# FakeTIA – PLC and HMI practice simulator

FakeTIA is a training program whose user interface is modelled on a typical PLC engineering suite. You can create a project, add a PLC and an HMI panel, write ladder (LAD) and SCL programs, design HMI screens, and run the program and HMI in a built-in simulator.

It runs entirely in the browser, with no installation, server or internet connection. It works on Linux, and on any system with a modern browser.

> **Disclaimer:** FakeTIA is an independent training project. It is not affiliated with, endorsed by, or connected to Siemens AG. "TIA Portal", "SIMATIC" and "S7" are trademarks of Siemens AG. The simulator only approximates real behaviour, so do not use it to validate real machine programs.

![Ladder online](screenshots/2-ladder-online-plcsim.png)

## Starting on Linux

```bash
git clone <this repo> && cd fakeTIA
chmod +x fakeTIA.sh
./fakeTIA.sh              # opens in an app window (Chromium/Chrome/Brave/Edge, else Firefox)
./fakeTIA.sh --example    # starts with the example project loaded
./fakeTIA.sh --install    # adds "FakeTIA" to your application menu
```

You can also open `index.html` directly in a browser.

Projects are saved in the browser's local storage (**Project > Save**, Ctrl+S). Use **Project > Export project to file** to write a `.ftia` file, and **Browse...** on the start page to load one.

## Practice workflow

1. **Portal view > Start > Create new project**, then **Project view**.
2. In the project tree, double-click **Add new device** and choose a CPU (e.g. *CPU 1214C DC/DC/DC*).
3. Open **PLC tags > Default tag table** and define tags (e.g. `Start` `%I0.0`, `Motor` `%Q0.0`). You can also type an address directly on a contact; a `Tag_n` is then created for it.
4. Open **Program blocks > Main [OB1]**:
   - Insert contacts and coils from the favourites bar (Shift+F2 / F3 / F7), or drag them from the **Instructions** task card.
   - Click `<??.?>` to enter an operand. Tab moves to the next operand.
   - Use **Open branch** (Shift+F8) and **Close branch** (Shift+F9) for parallel branches (e.g. a self-holding contact).
   - Timers, counters, comparators, math, MOVE, NORM_X/SCALE_X and calls of your own FC/FB blocks are available as boxes.
5. **Compile** (Ctrl+B). Errors appear in **Inspector > Info > Compile**; click one to jump to it.
6. **Start simulation** (toolbar). PLCSIM opens with the download dialog: **Load > Load > Finish** (Start all).
7. **Go online** (Ctrl+K) and switch **monitoring** on (glasses icon). Use the PLCSIM switches and push buttons to drive the inputs.
8. **HMI:** add a panel (e.g. *KTP700 Basic*) and connect it to the PLC. Open **Screens > Root screen** and drag objects from the **Toolbox**:
   - Buttons: in **Events**, set *SetBitWhileKeyPressed* on *Press*.
   - I/O fields, bars, gauges and switches: set the *Process tag*.
   - Lamps: in **Animations > Appearance**, map value 0 to grey and 1 to green.

   Picking a PLC tag creates the HMI tag automatically.
9. Select the HMI and click **Start simulation** to open the RT Simulator window.

**Tools > Load example project** (or `--example`) opens a complete conveyor project: start/stop latch, TON, CTU, analog scaling, an HMI screen and alarms.

## Features

| Area | What is simulated |
|---|---|
| Devices | S7-1200 / S7-1500-style CPUs; Basic/Comfort-style panels; device, network and topology views; IP, I/O addresses, clock/system memory |
| PLC tags | Tag tables, user constants, %I/%Q/%M addressing (bit/byte/word/dword), retain, monitoring |
| Blocks | OB (program cycle, startup, cyclic interrupt), FC, FB (single/multi instance), global and instance DBs |
| LAD | Contacts, coils, set/reset, SR/RS, edges, TP/TON/TOF/TONR, CTU/CTD/CTUD, compare, math, move, convert, scale, word logic, block calls, branches, online monitoring, modify value |
| SCL | IF/CASE/FOR/WHILE/REPEAT, timers/counters, FC/FB calls, syntax highlighting, monitoring column |
| Online | Compile, download dialog, PLCSIM (RUN/STOP/MRES, I/O panel, cycle time), online/offline compare, watch tables, diagnostics buffer |
| HMI | Screen editor (basic shapes, graphics, I/O fields, buttons, symbolic I/O, switch, bar, gauge, slider, date/time, alarm view, trend view), animations, events, HMI tags, connections, discrete alarms, runtime simulator |

## Files

```
index.html        app entry
css/tia.css       theme
js/core.js        helpers, icons, data types, addresses
js/model.js       catalog, project model, undo/redo, persistence
js/ui.js          menus, windows, dialogs, drag & drop
js/lad.js         ladder model, layout, rendering, execution
js/scl.js         SCL parser/compiler/interpreter
js/plc.js         compiler, PLC simulator (PLCSIM), download, online
js/editors.js     PLC editors (LAD, SCL, tags, DB, watch, device/network views)
js/hmi.js         HMI editors and runtime simulator
js/shell.js       main window, project tree, portal view, menus
fakeTIA.sh        Linux launcher
```
