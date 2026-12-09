# CapStudio — Installation & Code Signing Guide

> Complete guide for installing CapStudio on every platform, understanding code signing,
> and how to bypass OS trust gates without a paid certificate.

---

## Table of Contents

1. [Windows — MSIX Installation](#1-windows--msix-installation)
2. [Windows — EXE Installer (Recommended for end users)](#2-windows--exe-installer-recommended)
3. [macOS — DMG Installation](#3-macos--dmg-installation)
4. [Linux — AppImage & Deb](#4-linux--appimage--deb)
5. [Android — APK Sideload](#5-android--apk-sideload)
6. [iOS — IPA Sideload](#6-ios--ipa-sideload)
7. [Testing iOS on Mac (no device)](#7-testing-ios-on-mac-no-source-code-needed)
8. [Per-Platform Signing Reality](#8-per-platform-signing-reality)
9. [Microsoft Store — Free Publishing](#9-microsoft-store--free-publishing-for-capstudio)

---

## 1. Windows — MSIX Installation

The MSIX package is signed with a self-signed certificate. You must install this
certificate once before the MSIX will install cleanly.

### Step 1 — Download both files from the release

```
CapStudio-Windows-x64.msix
CapStudio-MSIX-Certificate.cer
```

### Step 2 — Install the Certificate in the Correct Store

> [!CAUTION]
> The certificate MUST go into **Local Machine → Trusted Root Certification Authorities**.
> Installing under "Current User" will NOT work and the MSIX will still be blocked.

1. Right-click `CapStudio-MSIX-Certificate.cer` → **Install Certificate**
2. On the wizard, select **"Local Machine"** *(not Current User)*
3. Click **Next** — Windows will prompt for administrator permission → **Allow**
4. Select **"Place all certificates in the following store"**
5. Click **Browse** → select **"Trusted Root Certification Authorities"**
6. Click **OK → Next → Finish**

### Step 3 — Verify the certificate is in the right place

Press `Win + R`, type:
```
certlm.msc
```
Navigate to **Trusted Root Certification Authorities → Certificates**
and look for **CapStudio** in the list.

### Step 4 — Install the MSIX

Double-click `CapStudio-Windows-x64.msix` — the yellow warning will be gone
and the **Install** button will be active.

---

### ⚡ Alternative — One PowerShell Command (run as Administrator)

```powershell
Import-Certificate -FilePath "C:\path\to\CapStudio-MSIX-Certificate.cer" -CertStoreLocation Cert:\LocalMachine\Root
```

Replace `C:\path\to\` with the actual folder where you saved the `.cer` file.
Then double-click the `.msix` — it will install immediately.

---

### Troubleshooting — Error 0x800B010A

| Symptom | Cause | Fix |
|---|---|---|
| "Publisher: Unknown", Install greyed out | Cert not installed at all | Follow Step 2 above |
| "Certificate could not be verified" (0x800B010A) | Cert installed under Current User instead of Local Machine | Re-install under Local Machine Root |
| Install button works but app won't launch | Missing VC++ runtime | Install [Microsoft Visual C++ Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) |

---

## 2. Windows — EXE Installer (Recommended)

The **Inno Setup `.exe` installer** requires no certificate at all.
Users just run it like any normal Windows installer.

```
CapStudio-Windows-x64-Setup.exe
```

1. Double-click the installer
2. Windows SmartScreen may show "Unknown publisher" → click **"More info" → "Run anyway"**
3. Follow the Next → Next → Install wizard
4. CapStudio is installed to `C:\Program Files\CapStudio\`

> [!TIP]
> For most end users, the EXE installer is far less friction than the MSIX.
> Recommend this as the primary download link.

---

## 3. macOS — DMG Installation

### Install

1. Download `CapStudio-macOS-Universal.dmg`
2. Double-click the DMG → drag **CapStudio.app** into `/Applications`
3. Eject the DMG

### Bypass Gatekeeper (required — app is not notarized)

macOS will block the app on first launch with *"cannot be opened because the developer cannot be verified"*. This is expected for open-source apps without a paid Apple certificate.

**Method A — Right-click workaround (easiest):**
1. Right-click (or Control+click) `CapStudio.app` in Applications
2. Select **Open**
3. Click **Open** in the dialog that appears
4. The app launches — macOS remembers this choice permanently

**Method B — Terminal (one command):**
```bash
xattr -dr com.apple.quarantine /Applications/CapStudio.app
```
After running this, double-click normally — no more warnings ever.

**Method C — System Settings:**
1. Try to open CapStudio normally (it will be blocked)
2. Open **System Settings → Privacy & Security**
3. Scroll down — you'll see *"CapStudio was blocked"*
4. Click **"Open Anyway"**

> [!NOTE]
> You only need to do this **once**. After the first approved launch, macOS
> remembers and CapStudio opens normally every time.

---

## 4. Linux — AppImage & Deb

### AppImage (Universal)

```bash
chmod +x CapStudio-Linux-x86_64.AppImage
./CapStudio-Linux-x86_64.AppImage
```

> If it doesn't launch, install FUSE: `sudo apt install libfuse2` (Ubuntu/Debian)

### Debian/Ubuntu (.deb)

```bash
sudo dpkg -i CapStudio-Linux-amd64.deb
sudo apt-get install -f   # fix any dependency issues
```

Then launch from Applications menu or:
```bash
capstudio
```

### Arch Linux (AUR)

```bash
yay -S capstudio
```

> [!NOTE]
> Linux has **no signing requirement** — no certificate needed. AppImage and deb
> packages install freely without any trust gate.

---

## 5. Android — APK Sideload

### Enable Unknown Sources

1. **Settings → Apps → Special app access → Install unknown apps**
2. Select your browser or file manager → enable **"Allow from this source"**

### Install

1. Download `CapStudio-Android.apk`
2. Open the APK from your file manager or browser notification
3. Tap **Install**

> [!TIP]
> Android accepts self-signed APKs natively — no certificate workaround needed.

---

## 6. iOS — IPA Sideload

iOS does not allow unsigned apps. Use one of these methods to sideload:

### Method A — AltStore (Recommended, free)

1. Install **AltServer** on your Mac/PC → [altstore.io](https://altstore.io)
2. Connect iPhone via USB → Trust the computer
3. Install **AltStore** onto your iPhone via AltServer
4. Open AltStore on iPhone → **My Apps → +** → select `CapStudio.ipa`
5. Sign in with your Apple ID when prompted

> [!NOTE]
> Free Apple ID = app expires every **7 days**. AltStore auto-refreshes when your
> Mac/PC is on the same Wi-Fi. Paid Apple Developer account = permanent.

### Method B — Sideloadly (GUI, easiest)

1. Download **Sideloadly** → [sideloadly.io](https://sideloadly.io)
2. Connect iPhone via USB
3. Drag `CapStudio.ipa` into Sideloadly
4. Enter your Apple ID → click **Start**

### Method C — ios-deploy (Terminal)

```bash
brew install ios-deploy
# Extract the .app from the IPA first:
unzip CapStudio.ipa -d Payload
ios-deploy --bundle Payload/Runner.app --debug
```

---

## 7. Testing iOS on Mac (no source code needed)

You **cannot** open an iOS `.app` directly on macOS — it's a different CPU/OS binary.
Use the iOS Simulator instead.

### Using Xcode Simulator (no device, no Apple ID)

1. Install **Xcode** from the Mac App Store (free)
2. Extract the app from the IPA:
   ```bash
   # Rename .ipa to .zip and unzip — OR:
   unzip CapStudio.ipa -d Payload
   # You now have Payload/Runner.app
   ```
3. Open **Xcode → Xcode menu → Open Developer Tool → Simulator**
4. Boot an iPhone model (e.g. iPhone 16 Pro)
5. Drag `Runner.app` onto the Simulator window → app installs instantly

**Or via Terminal:**
```bash
xcrun simctl install booted Payload/Runner.app
xcrun simctl launch booted com.capstudio.ai
```

> [!TIP]
> This works 100% offline, no Apple ID, no device — just Xcode and the `.ipa` file.

---

## 8. Per-Platform Signing Reality

| Platform | Format | Self-signed works? | Paid cert needed for seamless UX? | Cost |
|---|---|---|---|---|
| **Windows MSIX** | `.msix` | ⚠️ Manual cert install required | EV cert from DigiCert/Sectigo | ~\$300/yr |
| **Windows EXE** | `.exe` | ✅ Works, SmartScreen warning | Authenticode cert | ~\$200/yr |
| **Windows Store** | MSIX via Store | ✅ Microsoft signs for free | **None — Microsoft does it** | **Free** |
| **macOS** | `.dmg/.app` | ❌ Gatekeeper blocks | Apple Developer ID | \$99/yr |
| **macOS (notarized)** | `.dmg/.app` | ❌ | Apple Developer ID + Notarize | \$99/yr |
| **Linux** | `.AppImage/.deb` | ✅ No signing needed | No | **Free** |
| **Android** | `.apk` | ✅ Any keystore works | No | **Free** |
| **iOS (sideload)** | `.ipa` | ⚠️ 7-day expiry (AltStore) | Apple Developer Program | \$99/yr |
| **iOS (App Store)** | `.ipa` via Store | ❌ | Apple Developer Program | \$99/yr |

### macOS Gatekeeper Levels

| Signing Level | User Experience |
|---|---|
| Unsigned | ❌ "App is damaged, move to trash" |
| Self-signed | ❌ Same — Gatekeeper rejects non-Apple-chain |
| Ad-hoc signed (`codesign -s -`) | ⚠️ "Unidentified developer" — right-click → Open workaround needed |
| Apple Developer ID | ✅ Opens with one-click confirmation |
| Developer ID + Notarized | ✅ Opens instantly, fully silent |

> [!IMPORTANT]
> macOS does **not** have a "install certificate" workaround like Windows.
> The only path to zero-friction macOS distribution is a paid Apple Developer account.
> Until then, the `xattr -dr` command or right-click → Open is the user workaround.

---

## 9. Microsoft Store — Free Publishing for CapStudio

Microsoft has eliminated **all fees** for Store publishing and provides **free code signing**.

### What Changed

| | Before | Now |
|---|---|---|
| Individual developer account | \$19 one-time | ✅ **Free** (ID + selfie verification) |
| Company developer account | \$99 one-time | ✅ **Free** (Entra ID / DUNS number) |
| MSIX code signing | ~\$300/yr EV cert | ✅ **Free** (Microsoft re-signs during certification) |
| App hosting & CDN | Self-hosted | ✅ **Free** |
| Auto-updates | Manual | ✅ **Free, automatic via Windows Update** |

### What This Means

When CapStudio is published to the Microsoft Store:
- Microsoft automatically signs the MSIX with a **fully trusted Microsoft certificate**
- Users install with **zero warnings** — no manual cert install, no yellow dialogs
- **Windows Update** pushes new versions automatically
- Works on any Windows 10/11 PC out of the box

> [!IMPORTANT]
> The free signing **only applies to Store-distributed MSIX**.
> The GitHub Releases MSIX (sideloaded) still requires the manual certificate
> install described in Section 1. Publishing to the Store removes this friction entirely.

### Should CapStudio Be on the Microsoft Store?

**Pros:**
- ✅ Zero install friction for Windows users
- ✅ Free trusted code signing — no EV cert purchase
- ✅ Auto-updates built in
- ✅ Massive discoverability (hundreds of millions of Windows users)
- ✅ Free hosting and CDN
- ✅ GPL open-source apps are allowed

**Cons:**
- ⏱️ Store submission review process takes 1–3 business days
- 📋 Must comply with Store content policies (straightforward for a video editor)
- 💰 15% revenue cut — **not applicable** since CapStudio is free

> [!TIP]
> For a **free open-source GPL app** like CapStudio, the Microsoft Store is
> essentially all upside — free, trusted, auto-updated, discoverable.
> Register at [partner.microsoft.com](https://partner.microsoft.com) with a
> Microsoft account — no credit card needed.

---

## Quick Reference — "Which file should I download?"

| Your device | Recommended download |
|---|---|
| Windows 10/11 (64-bit) | `CapStudio-Windows-x64-Setup.exe` (easiest) |
| Windows 10/11 (64-bit, prefer MSIX) | `CapStudio-Windows-x64.msix` + `CapStudio-MSIX-Certificate.cer` |
| macOS (Apple Silicon or Intel) | `CapStudio-macOS-Universal.dmg` |
| Ubuntu / Debian Linux | `CapStudio-Linux-amd64.deb` |
| Other Linux | `CapStudio-Linux-x86_64.AppImage` |
| Android | `CapStudio-Android-Universal.apk` (or split ABI APKs) |
| iPhone / iPad | `CapStudio-iOS.ipa` (via AltStore or Sideloadly) |

---

*CapStudio is licensed under GNU GPL v3.0-only. Free and open source.*
