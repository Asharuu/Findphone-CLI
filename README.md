# Findphone-CLI (Windows Laptop, Python BLE Locator)

A terminal-based Bluetooth Low Energy (BLE) device locator and RSSI signal tracker for Windows, designed to survey nearby BLE devices and hunt/locate a companion Android phone running in beacon advertisement mode.

---

## 🚀 Key Features

- **Survey Mode (Default)**: Live in-place updating terminal table displaying all nearby BLE advertisements sorted descending by RSSI strength.
- **Hunt Mode (`findphone <target>`)**:
  - Targets a specific BLE Service UUID, advertised device name, or MAC address.
  - **Smoothed RSSI**: Exponential Moving Average (EMA) and windowed dampening to filter out erratic RF noise.
  - **Distance Tier Estimates**:
    - **`≥ -45 dBm`**: *arm's reach*
    - **`-60 dBm`**: *same table*
    - **`-72 dBm`**: *same room*
    - **`-85 dBm`**: *far, or behind cover*
    - **`< -85 dBm`**: *very far, or shielded*
  - **Visual Signal Bar**: Real-time signal strength meter in terminal.
  - **Stale Detection**: Instantly marks target as `[STALE / NO SIGNAL]` if no advertisement packets arrive within a few seconds.
- **Audio Feedback (`--sound`)**: Windows audio feedback (geiger-counter clicking cadence that accelerates as RSSI strengthens, transitioning into a continuous tone past -50 dBm). Mutes immediately if the signal goes stale.
- **Device Cache (`--list`)**: View previously-discovered devices from local cache (`~/.findphone_cache.json`) without rescanning.
- **Privacy Redaction (`--redact`)**: Masks MAC-style addresses (`AA:BB:**:**:**:FF`) and unnamed devices in survey mode for screen recording.

---

## ⚠️ Known Limitations

1. **No Remote Ringing**: Cannot force the phone to ring or play alarm audio (relies on passive BLE RF signal strength without cellular/cloud Find-My networks).
2. **Distance Only (No Direction / Bearing)**: A single laptop Bluetooth antenna measures signal attenuation, not angle of arrival / compass direction.
3. **Indoor RF Range**: Approximately 10–20 meters in open sight; significantly attenuated by walls, furniture, human bodies, bags, and phone cases.
4. **Coarse Signal Proxy**: Radio RSSI fluctuates naturally; trust the smoothed trend as you walk rather than an isolated reading.
5. **Companion Beacon App Required**: Android rotates its BLE MAC address periodically for privacy. The CLI relies on the companion Android app keeping a BLE peripheral beacon active with a fixed Service UUID or identifier.

---

## 📦 Installation & Setup

### Requirements
- Windows 10 / 11 with Bluetooth 4.0+ BLE central support.
- Python 3.10+ installed.

### Setup
```powershell
# 1. Clone or navigate to the project directory
cd d:\Proyek\Findphone-CLI

# 2. Create and activate a virtual environment
python -m venv .venv
.venv\Scripts\Activate.ps1

# 3. Install dependencies
pip install -r requirements.txt

# 4. Optional: Install the CLI tool in editable mode
pip install -e .
```

---

## 🛠️ Usage Examples

### 1. Survey Mode (Scan all nearby devices)
```powershell
python -m findphone.cli
# or if installed:
findphone
```

### 2. Survey Mode with Privacy Redaction (for screenshots/recordings)
```powershell
findphone --survey --redact
```

### 3. Hunt Mode by Device Name
```powershell
findphone Pixel_8
```

### 4. Hunt Mode by Service UUID with Audio Feedback
```powershell
findphone 0000ffff-0000-1000-8000-00805f9b34fb --sound
```

### 5. View Discovered Cache
```powershell
findphone --list
```

### 6. Command-Line Options (`--help`)
```text
options:
  -h, --help            show this help message and exit
  -s, --survey          Run survey mode to monitor and list all nearby BLE devices
  -l, --list            Display previously-seen devices from local cache
  --sound               Enable audio feedback in hunt mode
  --redact              Mask MAC addresses and unresolved names in survey mode
  -u UUID, --uuid UUID  Target Service UUID to hunt
  --stale-timeout SECS  Seconds of silence before marking signal as stale (default: 3.5s)
  -v, --version         show program's version number and exit
```

---

## 🧪 Running Tests

```powershell
.venv\Scripts\pytest -v
```
