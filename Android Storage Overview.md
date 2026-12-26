To understand Android and Linux mobile storage properly, think of your phone's internal storage as a **large warehouse divided into independent sections (partitions)**. Each section has a specific responsibility.

The important thing is that Android is not one single operating system file stored in one place. It is a collection of boot components, kernel images, hardware drivers, firmware blobs, system partitions, configuration files, and user data.

Let's build the picture from the physical storage level up to the running operating system, using your Nokia 2.1 as a reference.

# 1. Complete Android storage architecture

Think of the storage architecture in these layers:

```
SMARTPHONE
                 │
       ┌─────────▼──────────┐
       │  eMMC / UFS STORAGE│
       │  Physical Storage  │
       └─────────┬──────────┘
                 │
       ┌─────────▼──────────┐
       │   PARTITION TABLE  │
       │      GPT           │
       └─────────┬──────────┘
                 │
   ┌─────────────┼────────────────┐
   │             │                │
   ▼             ▼                ▼
BOOTLOADER     FIRMWARE         OS STORAGE
PARTITIONS     PARTITIONS       PARTITIONS
   │             │                │
   ▼             ▼                ▼
 lk2nd/        Modem           boot
 LK            DSP             system
 abl           Wi-Fi           vendor
               Bluetooth       product
                               userdata
```

The physical chip is the storage medium. GPT is the partition map that tells the device where each section begins and ends.

# 2. What each partition actually contains

Here is the purpose of the major partitions.

 BOOT CHAIN

 **Bootloader and startup**

 **1. `bootloader` / `abl` / `lk`**

 Starts the device, initializes hardware, selects the boot target and loads the next stage. The exact partition names depend on the manufacturer and chipset.

 **2. `boot`**

 Usually contains the Linux kernel and, depending on Android generation, the initial RAM filesystem (ramdisk).

 **3. `recovery`**

 Contains a separate recovery environment for factory resets, updates, maintenance and troubleshooting. Some devices combine recovery with boot-related images.

 **4. `system`**

 Contains the Android operating system itself:

- Android framework
- System libraries
- System services
- System applications
- Core binaries

 **5. `vendor`**

 Contains hardware-specific software:

- Qualcomm hardware libraries
- Hardware Abstraction Layers (HALs)
- Camera and audio libraries
- Display and GPU components
- Device-specific configurations

 **6. Firmware / modem partitions**

 Low-level firmware used by hardware processors:

- Modem firmware
- DSP firmware
- Wi-Fi firmware
- Bluetooth firmware
- Other peripheral firmware

 **7. `userdata`**

 Contains personal and application data:

- Installed applications
- Photos and videos
- Downloads
- App databases
- User settings

These are logical categories, not a promise that every device has a separate partition for each one.

# 3. How the partitions work together

This is the most important part: the bootloader doesn't directly start Android's interface. It starts a chain of software components.

flowchart TD

 A\["Power ON"\] --> B\["BootROM - Chipset internal ROM"\]

 B --> C\["Qualcomm Bootloader stages"\]

 C --> D\["LK / LK2nd / Bootloader"\]

 D --> E\["Boot configuration and verification"\]

 E --> F\["Load boot image"\]

 F --> G\["Linux Kernel"\]

 G --> H\["Initial RAM filesystem"\]

 H --> I\["First-stage init"\]

 I --> J\["Mount system and vendor"\]

 J --> K\["Android init"\]

 K --> L\["Hardware services and HALs"\]

 L --> M\["Zygote and Android Runtime"\]

 M --> N\["System Server"\]

 N --> O\["Launcher / Android UI"\]

Notice the relationship:

- **Bootloader:** gets the operating system started.
- **Kernel:** controls CPU, memory, devices and hardware drivers.
- **Ramdisk:** provides the initial filesystem and startup instructions.
- **System:** supplies the Android environment.
- **Vendor:** connects Android software to the actual hardware.
- **Firmware:** runs on dedicated hardware processors.

This explains why having a working Android `system` image alone is not sufficient to boot a phone.

# 4. What are System Blobs?

This is particularly important for your Nokia 2.1 Linux port.

Imagine you install a completely different operating system, such as Nura Linux.

Your new Linux distribution may provide its own:

- Kernel
- Init system
- Root filesystem
- Desktop environment
- Applications

But it doesn't automatically know how to operate every hardware component in the phone.

That's where proprietary vendor blobs come into the picture.

flowchart TD

 A\["Nura Linux Root Filesystem"\] --> B\["Linux Userspace"\]

 B --> C\["Kernel and Device Drivers"\]

 C --> D\["Hardware Interface"\]

 E\["Proprietary Firmware / Blobs"\] --> D

 D --> F\["Physical Hardware"\]

 F --> G\["Wi-Fi / Bluetooth / GPU / Audio / Camera"\]

**System blobs and firmware are not necessarily the same thing.**

| Component | Purpose |
|---|---|
| Kernel modules (`.ko`) | Extend kernel functionality |
| HAL libraries | Expose hardware functionality to userspace |
| Shared libraries (`.so`) | Provide hardware-specific software functions |
| Firmware (`.bin`, etc.) | Code loaded onto hardware processors |
| Configuration files (`.conf`, XML) | Define hardware behaviour |

For example, a Wi-Fi driver might be part of the Linux kernel, while the Wi-Fi chipset also requires separate firmware to operate.

This is why a Linux port can boot successfully but still have nonfunctional Wi-Fi, Bluetooth, GPU acceleration or camera support.

# 5. How the storage is physically represented

Now imagine opening a phone's internal eMMC storage using a partition manager.

You don't see folders such as `/system` and `/vendor` immediately. You first see partitions, each occupying a particular range of physical storage.

Here is a conceptual example (not actual Nokia 2.1 partition sizes):

 **Internal eMMC — conceptual partition map**

 Each rectangle represents a separate logical partition.

 Bootloader stages

 PBL-related boot chain / LK / boot configuration

 Boot

 Kernel + ramdisk

 Recovery

 Recovery kernel/environment

 System

 Android framework + applications + libraries

 Vendor

 Hardware-specific libraries and configurations

 Firmware partitions

 Modem / DSP / Wi-Fi / Bluetooth and other firmware

 Userdata

 Apps / photos / downloads / personal files

 Other partitions

 Misc / persist / metadata / configuration / security-related data

 Illustrative only. Actual partition order, names and sizes vary by device. Some bootloader components reside in separate storage regions or hardware ROM rather than ordinary GPT partitions.

One important distinction:

- A **partition** is a logical region of storage.
- An **image** (`boot.img`, `system.img`, `vendor.img`) is a file containing the data intended for a partition.
- A **filesystem** (ext4, F2FS, etc.) organizes files inside a partition.
- A **mount point** (`/system`, `/vendor`, `/data`) is where Linux makes that filesystem accessible.

# 6. Android vs Nura Linux: what changes?

This is where your Nokia 2.1 project becomes interesting.

You can have two different operating systems using the same physical hardware.

 **Android**

- Android kernel
- Android init
- Android framework
- Android HALs
- Android applications

 **Nura Linux**

- Linux kernel
- Linux init/userspace
- Alpine root filesystem
- Phosh desktop
- Linux applications

Both operating systems ultimately use the same:

- CPU and RAM
- GPU
- Display panel
- Wi-Fi and Bluetooth chips
- Audio hardware
- Modem
- Physical storage

However, their software interfaces and drivers must be compatible with the hardware.

For your Nokia 2.1:

| Component | Android | Nura Linux |
|---|---|---|
| Bootloader | Existing Qualcomm/OEM chain | Existing chain + lk2nd |
| Kernel | Android-compatible kernel | Linux kernel 7.1.3 in your tested port |
| Root filesystem | Android system/vendor environment | Alpine-based Nura rootfs |
| UI | Android Launcher | Phosh |
| Hardware support | Android vendor stack | Linux drivers + required firmware |
| Applications | APK | Linux packages |

**Important:** Your Nura Linux root filesystem does not need to be a copy of Android's `system` partition. It is a different operating system with its own filesystem hierarchy.

# 7. Where does lk2nd fit into all this?

Since you are using lk2nd on the Nokia 2.1, this is worth understanding separately.

flowchart TD

 A\["Nokia 2.1 Power ON"\] --> B\["Qualcomm BootROM"\]

 B --> C\["Existing OEM Boot Chain"\]

 C --> D\["lk2nd Bootloader"\]

 D --> E{"Choose boot target"}

 E --> F\["Android boot image"\]

 E --> G\["Nura Linux boot image"\]

 F --> H\["Android Kernel + Root Environment"\]

 G --> I\["Linux Kernel + Nura Rootfs"\]

 H --> J\["Android Operating System"\]

 I --> K\["Nura Linux + Phosh"\]

In your current tether-boot arrangement, the bootloader can load the Linux boot image and root filesystem from the SD card.

If you eventually install Nura Linux internally, the conceptual arrangement becomes:

```
INTERNAL eMMC
                   |
          ┌────────▼────────┐
          │ Existing Boot   │
          │ Chain + lk2nd   │
          └────────┬────────┘
                   |
          ┌────────▼────────┐
          │ Boot Selection  │
          └────────┬────────┘
                   |
          ┌────────┴─────────┐
          |                  |
          ▼                  ▼
    Android Images      Nura Linux Images
          |                  |
          ▼                  ▼
    Android Kernel       Linux Kernel
          |                  |
          ▼                  ▼
    Android System       Nura Rootfs
```

This is a conceptual dual-boot arrangement, not confirmation that your current partition table is already configured this way.

# 8. How to inspect the actual Nokia 2.1 storage

When you are booted into Nura Linux, you can inspect the actual partition layout rather than relying on an illustrative diagram.

Run:

```
echo "===== BLOCK DEVICES ====="
lsblk -o NAME,SIZE,TYPE,FSTYPE,LABEL,MOUNTPOINTS

echo "===== PARTITION TABLE ====="
cat /proc/partitions

echo "===== MMC DEVICES ====="
ls -l /dev/block/

echo "===== PARTITION LINKS ====="
ls -l /dev/block/by-name/ 2>/dev/null

echo "===== MOUNTS ====="
findmnt
```

If the relevant permissions allow it, also inspect:

```
sudo fdisk -l /dev/mmcblk0
```

Do not run formatting, partitioning or flashing commands during this inspection.

---

# 9. The bigger picture: what you should remember

 The five-layer smartphone architecture

 **Layer 1 — Boot infrastructure**

 BootROM · Bootloader · lk2nd · Verified Boot

 **Layer 2 — Kernel**

 Linux kernel · Device Tree · Drivers · Kernel modules

 **Layer 3 — Hardware support**

 Firmware · Blobs · HALs · Hardware libraries

 **Layer 4 — Operating system**

 Android System / Alpine Linux Rootfs

 **Layer 5 — User experience**

 Android Launcher / Phosh / Applications

**My recommendation:** The next step should be to understand the actual Nokia 2.1 partition table, including which partitions contain bootloader components, firmware, Android images and persistent data.

Useful official reading:

\-

\-

\-

I can also help you turn the actual output of `lsblk`, `/dev/block/by-name` and `fdisk` into a **Nokia 2.1-specific storage map**, identifying every partition and its purpose before you install Nura Linux internally.
