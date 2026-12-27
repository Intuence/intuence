# Research ledger: rented x86-64 guests, their IOMMU, their devices, and the virtio standard

| | |
|---|---|
| Date | 2026-12-22 |
| For | Owner item 578 (decision 1 of 2026-12-22): the Chief Security Architect's notes on guests without interrupt remapping, `csa-item-578-guests-without-remapping-2026-12-22.md` §5 and its addition 1, §6, in the Founder session's notes. It adds role 16's two later questions: a mark of hardware in virtio, and a place a disk-only writer cannot change |
| Question | Five questions:<br>1. Does each provider document a virtual IOMMU for its x86-64 guests, and does it remap interrupts?<br>2. Which device does the guest get for its network and its disk: virtio, NVMe, or the provider's own?<br>3. What is the current virtio standard, and what does it say about which memory a device may reach?<br>4. What does it say about devices built as real hardware, and is there a mark by which an honest one shows it?<br>5. Does a rented guest have a place that keeps a small value someone who can write only its disk cannot change, such as a virtual TPM or protected firmware variables? |
| Method | **Under what word.** The coordinating session gave the word for network use on 2026-12-22, on the Founder session's rules for reading sites: robots rules first, one request at a time, an honest name, and a stop at the first refusal.<br>**Who read.** The Chief Researcher alone, with no reading agents. Every request went out as `automated-reader/1.0`, one per command, each host's robots rules read first. Each page was read in memory and filtered by search terms. Nothing was saved.<br>**Searching.** Five web searches were used only to find pages. Nothing is claimed from a search result.<br>**The requests:**<br>• OASIS: robots twice (the first answer was lost to a piping error of mine), the folder listing twice, the 1.4 HTML once, and the 1.4 PDF twice;<br>• AWS: robots once, and four pages;<br>• Microsoft Learn: robots once, and three pages;<br>• Google Cloud: robots once, and three pages;<br>• Oracle: robots once, and two pages, one of them read twice.<br>**One slip.** AWS's robots rules ask for 5 seconds between requests, and two of its pages went 3 seconds apart. After that, every command checked the clock before sending. |
| Limits kept | Only providers' own public documentation and the virtio standard on its publisher's site, as the coordinating session allowed. No sign-in, account, trial or form. No refusal met. A third-party note that a search pointed to is outside what may be read here, and nothing is claimed from it (§4) |
| Rulings | None here. What the system does on such guests is item 578's record, and the owner's |
| Reviewed by | **No person has reviewed this ledger.** |
| Other sources | None. No source code was opened |

## 1. The virtio standard (questions 3 and 4)

**The current version** is *Virtual I/O Device (VIRTIO) Version 1.4*, OASIS Committee Specification 01, 8 April 2026 (V1). The publisher's folder lists 1.0 to 1.4, and 1.4 is the newest.

**What a device may touch** (V1, §2.7.5.1 and §2.8.15, PDF pp. 33 and 44, *required*):
- A device must not write to a buffer the driver gave it to read. It should not read a buffer given it to write, except for debugging or diagnostics. It must not write to any entry of the descriptor table.
- A stopped device must not touch any virtqueue memory, or any memory the virtqueue refers to (V1, PDF p. 70, in the section on device parts).
- **What was not found:** a sentence limiting a device to the memory its descriptors name. The searches for one found the per-buffer rules above, and the rule for platforms below. The standard was searched for these terms, not read whole, so this finding is "not found", not "absent".

**What the platform does instead** (V1, §6, PDF pp. 331–332, *required*):
- `VIRTIO_F_ACCESS_PLATFORM` (bit 33) says the device works on a platform where its access to memory is limited or translated, for example behind an IOMMU.
- A device *should* offer it if its memory access goes through addresses the platform translates, or is limited to what the platform grants. A driver *should* accept it if offered, and must then either turn the IOMMU off or set it up to translate.
- **If the bit is not offered, the driver must pass only physical addresses to the device.** So without that bit, the standard expects the device to reach physical memory directly.

**Devices built as real hardware.**
- `VIRTIO_F_ORDER_PLATFORM` (bit 36) says that memory accesses are ordered as the platform describes. If it is negotiated, the driver must use the barriers suited to hardware devices. A device may run a slower emulation mode if the bit is offered but not accepted (V1, §6).
- The standard *recommends* that a PCI device built as an add-in card offer both bits 33 and 36 (V1, §6.2). That is a recommendation, not a requirement.
- The standard's own introduction says virtio devices are found in virtual environments but are designed to look like physical devices to the guest (V1, §1).
- **So there is no mark that proves a device is real hardware.** Bits 33 and 36 are what an honest add-in card is recommended to offer. But an emulated device may offer them too: the project's own package turns platform access on for its virtio devices (the CSA's note, citing ADR-0007). And a real card may leave them out, since they are only recommended. The bits can disprove nothing and prove nothing.

## 2. The providers (questions 1, 2 and 5)

All pages were read on 2026-12-22. "Not documented" means no provider page found, by the pages read or by a web search, says it. "Not read" means the provider's documentation was not read at all.

| Provider | Virtual IOMMU; interrupt remapping | Network device | Disk device | A place a disk-only writer cannot change |
|---|---|---|---|---|
| **Amazon EC2** | Not documented (P1–P4; one search) | The provider's own Elastic Network Adapter (P2) | Amazon EBS volumes appear as **NVMe** on instances built on the Nitro System (P1) | **NitroTPM**, a virtual device provided by the Nitro System that conforms to TPM 2.0. It stores keys and measures the boot (P3). A UEFI non-volatile variable store holds the Secure Boot keys, which persist across reboots (P4). Where either is kept relative to the instance's disks is not stated in the parts read |
| **Microsoft Azure** | Not documented (P5–P7; one search) | With Accelerated Networking, **SR-IOV virtual functions of real NICs**: NVIDIA ConnectX-3, ConnectX-4 Lx and ConnectX-5, or Microsoft's own MANA. The function is withdrawn and restored while the VM runs, for host maintenance and live migration (P5) | **SCSI** on older sizes, **NVMe** on newer ones, and some sizes are NVMe-only. Azure Boost moves storage processing to dedicated hardware (P6) | **A vTPM** under Trusted Launch: TPM 2.0, a dedicated instance that runs in a secure environment outside the reach of any VM. Also Secure Boot (P7) |
| **Google Compute Engine** | Not documented (P8–P10; one search) | **gVNIC**, the provider's own, which succeeds VirtIO-Net and replaces it as the only supported interface on the series the page names. VirtIO-Net remains on older series (P8) | The **NVMe** or the **SCSI** interface. The kind of SCSI controller is not stated in the parts read (P9) | **A dedicated vTPM** and UEFI Secure Boot under Shielded VM (P10). Where the vTPM's state is kept is not stated in the parts read |
| **Oracle Cloud Infrastructure** | Not documented in the pages read; no search made for it | **Paravirtualized**, for which the page has Oracle's VirtIO drivers installed, or **hardware-assisted SR-IOV**, through the VFIO framework (P11) | **Paravirtualized**, the default for boot and block volumes, needing the same VirtIO drivers; or **iSCSI** (P11) | **A TPM**, with Secure Boot and Measured Boot. On VM shapes the three are enabled together (P12). Whether the TPM is virtual, and where its state is kept, is not stated in the parts read |
| Hetzner, DigitalOcean, Akamai (Linode), OVHcloud, Vultr, Alibaba Cloud, IBM Cloud, Scaleway | Not read | Not read | Not read | Not read |

## 3. What this means for the CSA's notes

This is a reading, not a decision.
- **Question 1:** none of the four providers read documents a virtual IOMMU or interrupt remapping for its guests. So on their guests, as documented, row A of the CSA's note applies to every driver that moves.
- **Question 2:** **virtio is the exception, not the rule**, among these four:
  - Oracle's paravirtualized devices are virtio, and so is Google's VirtIO-Net, on older series only.
  - AWS gives its own network device and NVMe disks.
  - Google gives its own network device, with NVMe or SCSI disks.
  - Azure's fast network is a **real NIC passed through**, which appears and disappears while the guest runs.

  So answer D, which covers virtio only, would reach few of these guests. Azure's passed-through functions are exactly the case the CSA's addition 1 names: real hardware, removable, and arriving after the start. D refuses all three.
- **Questions 3 and 4:** the standard gives no mark by which a device proves it is host-provided or real (§1). That supports the CSA's conclusion that D rests on a declaration the kernel cannot check.
- **Question 5:** all four offer a TPM to their guests. AWS and Azure say it conforms to TPM 2.0, and Azure says its vTPM runs outside the reach of any VM. A TPM 2.0 non-volatile index or counter is the kind of place item 579's floor and item 578's declaration need. Two things stay unread for every provider:
  - **Whether the vTPM's state survives** a stop, a move or a restore.
  - **Whether that state follows the guest** when the guest's disk is copied, or a machine image is made from it. That decides whether a cloned guest brings its declaration and floor along, which the CSA's addition 2, §7 names.

## 4. What stays unresolved

- **Interrupt remapping on EC2.** A web search pointed to a note by an engineer, on a third-party mirror and on his own site. It says some large EC2 instances present an IOMMU that remaps interrupts without translating DMA. That note is not the provider's documentation, which is all the coordinating session allowed, so it was not read and nothing is claimed from it. Whether to read the author's own page is that session's call.
- **The vTPM's lifetime and cloning** at each provider (§3).
- **The SCSI controller** Google uses.
- **The providers not read** (§2's last row).
- **The whole virtio standard** was searched by term, not read whole (§1).

## Sources

| ID | Source | Address | Read |
|---|---|---|---|
| V1 | OASIS, *Virtual I/O Device (VIRTIO) Version 1.4*, Committee Specification 01, 2026-04-08. PDF SHA-256 `497b7b98…` | `https://docs.oasis-open.org/virtio/virtio/v1.4/cs01/virtio-v1.4-cs01.pdf` (also its HTML) | Searched by term: §1, §2.7.5.1, §2.8.15, the device-parts section (PDF p. 70), §6 (pp. 331–333) |
| P1 | AWS, *Amazon EBS volumes and NVMe* | `https://docs.aws.amazon.com/ebs/latest/userguide/nvme-ebs-volumes.html` | Lines on NVMe and Nitro |
| P2 | AWS, *Enable enhanced networking with ENA on your EC2 instances* | `https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/enhanced-networking-ena.html` | Lines on ENA and Nitro |
| P3 | AWS, *NitroTPM for Amazon EC2 instances* | `https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/nitrotpm.html` | Lines on NitroTPM |
| P4 | AWS, *UEFI Secure Boot* | `https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/uefi-secure-boot.html` | Lines on the variable store |
| P5 | Microsoft Learn, *Accelerated Networking overview* | `https://learn.microsoft.com/en-us/azure/virtual-network/accelerated-networking-overview` | Lines on SR-IOV and the NICs |
| P6 | Microsoft Learn, *NVMe overview* (Azure virtual machines) | `https://learn.microsoft.com/en-us/azure/virtual-machines/nvme-overview` | Lines on SCSI, NVMe and Azure Boost |
| P7 | Microsoft Learn, *Trusted Launch* | `https://learn.microsoft.com/en-us/azure/virtual-machines/trusted-launch` | Lines on Secure Boot and the vTPM |
| P8 | Google Cloud, *Using Google Virtual NIC* | `https://docs.cloud.google.com/compute/docs/networking/using-gvnic` | Lines on gVNIC and VirtIO |
| P9 | Google Cloud, *Set a persistent device name in a Linux VM* | `https://docs.cloud.google.com/compute/docs/disks/set-persistent-device-name-in-linux-vm` | Lines on the disk interfaces |
| P10 | Google Cloud, *Shielded VM* | `https://docs.cloud.google.com/compute/shielded-vm/docs/shielded-vm` | Lines on Secure Boot and the vTPM |
| P11 | Oracle, *Editing the Launch Options for an Instance* | `https://docs.oracle.com/en-us/iaas/Content/Compute/Tasks/edit-launch-options.htm` | Lines on networking types and boot volume attachment (two requests) |
| P12 | Oracle, *Shielded Instances* | `https://docs.oracle.com/en-us/iaas/Content/Compute/References/shielded-instances.htm` | Lines on Secure Boot, Measured Boot and the TPM |

Robots rules were read first at each host: `docs.oasis-open.org` (no restriction), `docs.aws.amazon.com` (allowed, with a 5-second delay), `learn.microsoft.com`, `docs.cloud.google.com` and `docs.oracle.com` (allowed).
