# SINON

**Software Installer Not Officially Notarised**

*A gift, accepted.*

[Wiki](https://gitlab.com/lu.cy/sinon/-/wikis/home)
 | [Contributing](CONTRIBUTING.md)
 | [License](LICENSE)
 | [Ko-fi](https://ko-fi.com/gooseythelucy)

SINON is a software jailbreak installer for Hyundai Motor Group's Linux-based Standard-class Gen5W (`S5W_L`) in-car infotainment systems using the UNECE update path.

> [!warning] Use SINON at your own risk
> Modifying your vehicle's software can be incredibly risky.
> By using SINON, its affiliated projects, or software installed through it, you accept full responsibility for any detrimental effects arising from its use, including, but not limited to:
> - loss of warranty coverage
> - a bricked head unit
> - thermonuclear war
> - dead USB flash drives; or
> - getting fired after your in-vehicle infotainment system guides you into a pond.
>
> Modifying your vehicle in this way may be illegal in your jurisdiction.
> It is your responsibility to ensure you comply with all applicable laws and regulations.
>
> While great care is taken to reduce the risk of Bad Things happening, SINON is provided as-is and without warranty.

> [!important] SINON is free software
> If you paid for SINON, or paid someone to install it for you, you were scammed. Ask for your money back.
>
> SINON has no paid edition, activation fee, authorised reseller, or approved installation service. Installation is intentionally simple and fully documented in the [SINON Wiki](https://gitlab.com/lu.cy/sinon/-/wikis/home).

[[_TOC_]]

## Support SINON

SINON is developed independently and made available free of charge. Researching the platform, writing and reviewing code, maintaining documentation, preparing multi-gigabyte update packages, and testing changes on real hardware all take considerable time, effort, storage space, and. Physical testing also requires access to vehicles or head units, USB media, test equipment, and substantial storage.

Donations help me continue this work across SINON and related Gen5W projects, including further compatibility testing and documentation.

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/gooseythelucy)

Donations are entirely optional and do not purchase support, development priority, features, or any guarantee of compatibility.

## Compatibility

SINON is designed to be compatible with Standard-class Gen5W (`S5W_L`) vehicles using the UNECE updater path. You can check which updater path your vehicle uses at [Gen5W Quick Check](https://gen5w-check.jailbreak.guide/).

### Compatibility status

| Vehicle | Market | Installed software | Update software | Result |
|---|---|---|---|---|
| 2023 Hyundai IONIQ 6 | Australia | `260319` | `260319` | Confirmed |
| 2023 Hyundai IONIQ 6 | Europe | `260128` | `260128` | Confirmed |
| 2024 Hyundai INSTER | Europe | `260128` | `260128` | Confirmed |
| 2025 Kia Ceed PD | Europe | `260128` | `260128` | Confirmed |

Additional vehicles and software versions are currently being tested.

Hyundai patched the current installation method in software version `260820`, released as part of the 2026 November infotainment update. The patch is not retroactive: a vulnerable earlier version may still be able to install SINON while upgrading to a modified `260820` update. Once `260820` is running, however, the current method cannot be used to install or reinstall SINON.

Do not assume compatibility just because the builder accepts an update. The builder is designed to apply the install to any valid update, but it does not (and cannot guarantee compatibility).

If your vehicle uses a different software platform or updater path:

- For a non-UNECE `S5W_L` system, either [usb2root](https://github.com/CloudPapi/gen5w-s5w_l-usb2root) or [SCOURGE](https://github.com/nickles-lee/hkg_SCOURGE) may be a suitable alternative.
- For an `S5W_M` system, see [NEMESIS](https://github.com/xwtk/hmg_nemesis) or [HMG-API](https://github.com/Open-HMG/HMG-API).

SINON is unaffiliated with and does not endorse any of the above projects. These links are provided only to direct owners of incompatible vehicles towards potentially relevant alternatives.

## Philosophy

SINON is intended to be a foundation for Linux-based jailbreaks, not a collection of vehicle modifications. It aims to touch as few files and make as few changes to the root file system as possible.

SINON's features include:
- placing SMACK into permissive mode so that its access-control policy does not prevent payloads from working
- providing a small USB payload runner for executing user-supplied code as root
- adding a visible entry to the Settings application confirming that SINON is installed
- providing a boot-time recovery path for emergency recovery
- supporting clean uninstallation
- providing an entry point to install other projects, including its future companion project, Overripe.

SINON deliberately does not provide vehicle features such as:
- wireless CarPlay or Android Auto
- phone-projection turn-by-turn directions in the instrument cluster or head-up display
- automatic changes to, or disabling of, vehicle settings
- manual battery preconditioning controls; or
- CarPlay Ultra.

Some of these features may be technically possible on the platform, but they are intentionally outside SINON's scope. Users who want these features should refer to Overripe as some may eventually be available as separate mod packages in the future.

Keeping SINON small makes it easier to understand, maintain, recover, and remove. Installing SINON should not silently turn the head unit into something else; it should give its owner a reliable way to decide what runs on it, no matter what that software may be.

## Responsible use

SINON is intended for lawful use on systems you own or have permission to modify. It does not grant permission to violate applicable laws, interfere with vehicle safety systems, or infringe the rights of others.

The creators of SINON do not support using SINON to:
- defeat driver-distraction safeguards for use while a vehicle is in motion
- track, monitor, or collect information about individuals without their express consent and knowledge
- access or modify vehicles, systems, or property without the owner's express consent and knowledge
- deliberately damage property; or
- knowingly endanger vehicle occupants or other road users.

No assistance will be provided for these or similarly unethical use cases. Contributions designed to enable them will be rejected, and people seeking such assistance may be restricted from contributing or otherwise participating in the project.

This responsible-use statement is a project policy. It does not add restrictions to the rights granted under this project's license.

## Usage

SINON’s builder creates an installation update from an untouched official Hyundai update. Always use firmware intended for your exact vehicle and region.

Download the release for your computer's operating system from the [releases page](https://gitlab.com/lu.cy/sinon/-/releases).

### Create the installation update

```sh
./target/release/sinon-builder --update-dir "/path/to/stock-update" --output "/path/to/SINON-update"
```

The output directory must not already exist.

Format an empty USB drive as exFAT, then copy the **contents** of `SINON-update` directly to the USB root. Do not copy the enclosing `SINON-update` directory itself.

Safely eject the USB drive, insert it into the vehicle, and start the normal USB software-update process. Keep the vehicle powered and the USB connected until the update has finished and the system has rebooted.

After rebooting, open Settings -> General -> Version Info. A SINON entry displaying the installed version confirms that installation completed.

### Run a payload

Place a shell script named `payload.sh` in the root of a USB drive:

```sh
#!/bin/sh

printf '%s\n' "Hello from SINON." > ./SINON-PAYLOAD.txt
```

Insert the USB drive after the infotainment system has booted. SINON runs `payload.sh` as root, using the USB root as its working directory.

The script does not need to be marked executable because SINON runs it through `/bin/sh`. Standard output and standard error are discarded, so payloads should write any required output to the USB themselves.

When it can write to the payload USB, SINON creates or updates SINON.log beside the selected script with its execution status.

For complete installation, payload, recovery, and uninstallation instructions, see the [SINON Wiki](https://gitlab.com/lu.cy/sinon/-/wikis/home).

## AI usage and contribution rules

SINON is human-led. Its code is reviewed by humans, and the codebase is understood in its entirety. AI-assisted tools have been primarily used for testing and code quality review within SINON, as a last-resort check to prevent human errors from slipping through (although Rust already helps here).

`AGENTS.md` was drafted with AI assistance and reviewed by a human. I do not know how agent instruction files are supposed to work and have no real interest in learning, but people *will* try to vibe code nonsense for this project. Giving their agents some rules to follow is probably better than leaving them entirely unsupervised.

SINON is designed to be human-first, readable, and easily understood. The unfortunate reality of the world in `[CURRENT_YEAR]` is that vibe coded slop is inescapable. Therefore, it's not possible nor reasonable to prohibit the use of AI tools in contributions to SINON.

Instead, any AI use must be disclosed in merge requests, issues, and other submitted contributions. Contributors must understand the code they submit in its entirety.

Every merge request will be reviewed by a human. Reviewers may also use AI-assisted tools as part of that review. Contributions will only be accepted when the code meets the project's quality standards and the contributor demonstrates an understanding of the submitted work.

See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) for more information.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or merge request.

## License

SINON is free and open-source software licensed under the [GNU General Public License version 3 only](LICENSE).

Copyright © 2026 SINON contributors.

## Disclaimer

SINON is an independent project and is not affiliated with, authorised by, or endorsed by Hyundai Motor Group, its brands, subsidiaries, suppliers, or affiliates.

All product names and trademarks belong to their respective owners.
