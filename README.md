# Elden Ring Non-Steam Co-op (`ersc-gui`)

Play **Elden Ring Seamless Co-op** with friends using an easy one-click launcher — **with Steam achievements still popping up on your real Elden Ring account**.

---

## What You Need
- **Elden Ring** installed on PC
- **Steam** running in the background
- Everyone in your party using the **same release zip** and the **same password**

---

## How to Install (6 Easy Steps)

1. **Download** `SeamlessCoop-Pack-v0.2.0.zip` from the [**Releases page**](https://github.com/sinvenus0802/EldenRIng-Non-Steam-Coop/releases/latest).
2. **Extract the entire zip** into one folder (keep all files together — do **not** run it from inside the zip).
3. **Paste the `"Paste these inside game"` files** into your `ELDEN RING\Game` folder before opening `ersc-gui.exe` (if present in your package).
4. Open **`ersc-gui.exe`**.
   - *If Windows SmartScreen shows a warning:* click **More info → Run anyway**.
5. On the **Overview** tab, click **Auto-Detect** (or **Browse**) to select your **`ELDEN RING\Game`** folder (the folder that contains `eldenring.exe`).
6. Go to the **Mod Files** tab and click **Install SeamlessCoop Files**.

---

## How to Play Co-op with Friends

1. Open the **Session** tab and set a **Co-op Password** (default: `Sinvenus`).
   - Everyone in your group **must** use the exact same password.
2. Click **Save Settings**.
3. Go back to **Overview** and click **▶ Seamless Co-op**.
   - The achievement bridge (`ersc_ach_bridge.exe`) starts automatically in the background and closes automatically when you exit Elden Ring.
4. In-game:
   - **Host:** use the **Tiny Great Pot** to open your world.
   - **Friend(s):** use the **Effigy of Malenia** to join.
   - **Leave party:** use the **Separating Mist**.

---

## How to Play Normal (Vanilla) Elden Ring

- Open **`ersc-gui.exe`** and click **Play Vanilla** on the **Overview** tab.
- It automatically removes any leftover `steam_appid.txt` and launches plain Elden Ring through Steam (`1245620`) with no co-op mod running.

---

## Common Questions & Troubleshooting

- **Do my friends need to download anything else?**
  Everything for the GUI launcher, achievement bridge, and Seamless Co-op (`ersc-gui.exe`, `ersc_ach_bridge.exe`, `sinvenus_coop.dll`, `ersc_launcher.exe`, `steam_api64.dll`, and `SeamlessCoop\`) is already inside the zip. Any additional third-party online/network files are **not** bundled here — add your own if your setup requires them.
- **Do Steam achievements still work?**
  Yes. Achievements unlock on your real Elden Ring (`1245620`) account automatically (Steam only pops achievements you haven't already unlocked).
- **Steam says "Playing" after I close the game:**
  This release automatically watches `eldenring.exe` and shuts down the achievement bridge when the game closes.
- **My friend turns invisible when riding Torrent with a new skin:**
  Switch back to the **default Torrent skin** and restart Elden Ring.
- **Where are my co-op saves?**
  Seamless Co-op uses separate save files (`.co2` by default), so your normal vanilla `.sl2` saves stay untouched.

---

## What's Inside the Zip
- `ersc-gui.exe` — GUI launcher, settings editor & mod installer
- `ersc_ach_bridge.exe` — Companion Steam achievement bridge (`1245620`)
- `sinvenus_coop.dll` — Achievement forwarding hook
- `ersc_launcher.exe` — Seamless Co-op launcher
- `steam_api64.dll` — Steam API library
- `SeamlessCoop\` — Mod library (`ersc.dll`), default settings, locale & crashpad
- `README.txt` — Quick offline setup guide

---

## Building from Source (Developers)
```powershell
cargo build --release --workspace
```
