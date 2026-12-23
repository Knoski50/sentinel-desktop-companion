# Installation and updates

Run Sentinel-Setup-x64.exe for the current user. NSIS writes the x64 binary to %LOCALAPPDATA%\Programs\Sentinel and creates a Start Menu entry and Apps uninstall entry. Desktop shortcut and sign-in are optional. Close other copies first. Setup requests a graceful close and aborts on timeout. Preferences stay in %LOCALAPPDATA%\Sentinel. Uninstall defaults to retaining preferences. Portable users extract Sentinel-Portable-x64.zip to a writable folder outside that installation path.

## Repository access

The origin is https://github.com/Knoski50/sentinel-desktop-companion. Public releases are readable without credentials. While private, create a fine-grained GitHub token limited to this repository with Contents read access. In Windows Credential Manager → Windows Credentials → Add a generic credential, enter Sentinel.GitHub as address, your GitHub username and the token as password. Remove the credential to revoke local access. Revoke the token in GitHub if necessary. Do not paste secrets into settings, source, issue reports or command lines.

The Updates page uses /repos/Knoski50/sentinel-desktop-companion/releases/latest. Without a credential, the request is anonymous. GitHub may return 404 for a private repository or when there is no published stable release. Disable daily checks for fully offline operation. A daily attempt is enabled by default, persisted across restarts. Manual checks bypass the schedule. Hidden, fullscreen, memory saver and Silent block both operations. An in-progress request can be cancelled when the mode changes. Only canonical stable vMAJOR.MINOR.PATCH releases with expected assets qualify. A tag alone is insufficient. The panel shows a short excerpt of notes. Read the complete release on GitHub.

Download and install requires confirmation and rechecks the selected tag. A one-shot PowerShell helper downloads through GitHub's asset API over HTTPS. It checks byte count and SHA-256 against the matching manifest line before opening an archive or launching setup. The manifest shares the release trust boundary. It cannot protect against compromise of the publishing account. Protect tags and production credentials. No binary signing is included.

## Recovery

If a request fails, verify token permissions, Windows PowerShell policy, free space and asset names. Retry from Updates. Windows policy or antivirus may block installation. An interrupted download can leave an unused Sentinel-GUID staging directory beside the executable. Remove it after confirming the helper has exited. Do not run partial files. With Sentinel closed, restore Sentinel.exe.previous beside the original binary and emblem.json.previous in the preferences directory by copying them over their respective originals. Manual setup upgrades also retain Sentinel.old. Portable replacement uses a same-directory atomic swap. Failures after shutdown may require manual relaunch. Do not switch between installed and portable while an update is in progress.

## Publishing a future version

1. Obtain approval before pushing any production tag. Configure a protected production environment with required reviewers where supported, restrict v* tags and limit write access. The workflow relies on these repository protections for human enforcement.
2. Update Cargo.toml, Cargo.lock, NSIS display versions, About and updater user agent, changelog and docs. Run build.ps1 with stable Rust MSVC, Windows SDK and C++ tools. Install NSIS 3 and compile setup.nsi with makensis. The PowerShell helper is embedded at compile time.
3. Push main and review the Windows workflow artifact. The Windows job tests the source, verifies checksum rejection and a failed swap, installs twice on the runner, and packages the portable executable, installer, source and manifest. Source excludes generated dist files.
4. Only after approval, push a matching vMAJOR.MINOR.PATCH tag on the reviewed commit. The publish job alone has contents write permission. Verify the four assets, release notes and hashes on GitHub. Exercise updates from an older installation and portable copy in a disposable Windows account.
