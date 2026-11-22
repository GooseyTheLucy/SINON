# SINON

**Software Installer Not Officially Notarised**

*A gift, accepted.*

[Wiki](https://gitlab.com/lu.cy/sinon/-/wikis/home)
 | [Contributing](CONTRIBUTING.md)
 | [License](LICENSE)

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

[[_TOC_]]

## Compatibility

SINON should be compatible with any unpatched `S5W_L` vehicle using the UNECE updater path. You can check which updater path your vehicle uses at [Gen5W Quick Check](https://gen5w-check.jailbreak.guide/).

Hyundai may patch the installation method in future firmware versions. It has currently been confirmed working on software versions up to and including `260319`.

SINON has not been tested on every compatible vehicle. It was developed and tested on an Australian market Hyundai IONIQ 6.

If your vehicle uses a different software platform or updater path:

- For a non-UNECE `S5W_L` system, [SCOURGE](https://github.com/nickles-lee/hkg_SCOURGE) may be a suitable alternative.
- For a `S5W_M` system, see [NEMESIS](https://github.com/xwtk/hmg_nemesis).

SINON is unaffiliated with, and does not endorse either project. These links are provided only to point owners of cars that aren't compatible with SINON towards potentially relevant alternatives.

## Philosophy

SINON is intended to be a foundation for Linux-based jailbreaks, not a collection of vehicle modifications. It aims to touch as few files and make as few changes to the root file system as possible.

SINON's features include:
- placing SMACK into permissive mode so that its access-control policy does not prevent payloads from working
- disabling the Bluelink provided OTA update feature (OTA updates are still available via USB)
- providing a small USB payload runner for executing user-supplied code as root
- adding a visible entry to the Settings application confirming that SINON is installed
- provides a boot-time recovery path for emergency recovery
- supports clean uninstallation; and
- provides an entry point to install other projects, including its companion project, Overripe.

SINON deliberately does not provide vehicle features such as:
- wireless CarPlay or Android Auto
- phone-projection turn-by-turn directions in the instrument cluster or head-up display
- automatic changes to, or disabling of, vehicle settings
- manual battery preconditioning controls; or
- CarPlay Ultra.

Some of these features may be technically possible on the platform, but they are intentionally outside SINON's scope. Users who want these features should refer to Overripe as they may be available as Overripe mod packages.

Keeping SINON small makes it easier to understand, audit, recover, and remove. Installing SINON should not silently turn the head unit into something else; it should give its owner a reliable way to decide what runs on it, no matter what that software may be.

## Responsible use

SINON is intended for lawful use on systems you own or have permission to modify. It does not grant permission to violate applicable laws, interfere with vehicle safety systems, or infringe the rights of others.

The creators of SINON do not support using SINON to:
- defeat driver-distraction safeguards for use while a vehicle is in motion
- track, monitor, or collect information about individuals without their express consent and knowledge
- access or modify vehicles, systems, or property without the owner's express consent and knowledge
- deliberately damage property; or
- knowingly endanger vehicle occupants or other road users.

No assistance will be provided for these or similarly unethical use cases, and contributions designed to enable them will be rejected and you may be restricted from contributing to SINON.

This responsible-use statement is a project policy. It does not add restrictions to the rights granted under this project's license.

## Usage

<!-- add usage instructions and information once implemented -->

For complete installation, payload, recovery, and uninstallation instructions, see the [SINON Wiki](https://gitlab.com/lu.cy/sinon/-/wikis/home).

## AI usage and contribution rules

SINON's code was written entirely by hand, reviewed by humans, and the codebase is understood in its entirety. AI-assisted tools have been used for testing and code quality review within SINON, as a last-resort check to prevent human errors from slipping through (although Rust already helps here). 

SINON is designed to be human-first, readable, and easily understood. The unfortunate reality of the world in `[CURRENT_YEAR]` is that vibe coded slop is inescapable. Therefore, it's not possible nor reasonable to prohibit the use of AI tools in contributions to SINON.

Instead, any AI use must be disclosed in merge requests, issues, and other submitted contributions. Contributors must understand the code they submit in its entirety.

Every merge request will be reviewed by a human. Reviewers may also use AI-assisted tools as part of that review. Contributions will only be accepted when the code meets the project's quality standards and the contributor demonstrates an understanding of the submitted work.

See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) for more information.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or merge request.

## License

SINON is free and open-source software licensed under the [GNU General Public License version 3](LICENSE)

Copyright © 2026 SINON contributors.

## Disclaimer

SINON is an independent project and is not affiliated with, authorised by, or endorsed by Hyundai Motor Group, its brands, subsidiaries, suppliers, or affiliates.

All product names and trademarks belong to their respective owners.