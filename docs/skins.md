# Creating a Sentinel skin

Open Settings once to create `%LOCALAPPDATA%\Sentinel\Import`. Extract the example archive. Copy **folders** Jade and Midnight into Import. Each immediate child needs its own skin.json. In Appearance or Dialogue, click **Import folders or ZIP**. Pick a thumbnail. Custom skins can be removed by selecting them and choosing **Remove selected**. Alternatively place one flat ZIP per skin in Import. See [package limits](companion.md). The import source stays intact. Remove that source if you do not want to reimport it later.

The installed library is `%LOCALAPPDATA%\Sentinel\skins\<id>`. Import scans up to 32 input folders at a time. The gallery scans up to 64 installed folders. Unique IDs are shared between both types. Duplicate IDs, reserved built-ins, unsupported versions, unexpected fields, nested directories, links, reparse points and extra files are rejected. To revise a skin, change its ID or remove its old copy first. If an active package disappears, restart to restore Crimson or ROG Tactical.

## Version 1

Start with the complete [Jade](../examples/Jade/skin.json) or [Midnight](../examples/Midnight/skin.json) JSON. All fields are required, even when only relevant to the other skin type. UTF-8 JSON is limited to 8 KiB. Packages are declarative and may contain only the files below. No ZIP extraction takes place inside Sentinel.

| Fields | Values |
| --- | --- |
| id | 1–40 lowercase ASCII letters, digits and hyphens. Avoid Windows device names and prefixes com or lpt. |
| name, author, font | 1–48 UTF-8 bytes each. Keep names short for gallery cards. Use installed Windows fonts. |
| version, kind | Integer 1 and either emblem or dialogue |
| accent, background, border, text | Decimal RGB integers, 0 through 16777215. For example 16711680 gives red. Accent also colors emblem glow. |
| opacity, thickness, radius | 40–100 percent relative to user opacity, 0–4 border width, 0–30 logical corner radius |
| padding, size | 8–28 horizontal padding and 10–24 font size. Size 16 leaves the user's font preference unchanged. |
| heading, pointer, typing | Boolean header, speech pointer and permission to use the user's typewriter setting |
| entrance, exit | Boolean slide/fade in and fade out. False gives an immediate transition. |
| speed, intensity, sweep | 10–250 percent speed, 0–150 percent glow strength and a Boolean sweep switch. Zero intensity gives static artwork. Profiles can suppress motion. |

Dialogue folders contain only skin.json. Emblem folders also require emblem.png and thumbnail.png. Use nonanimated 8-bit RGBA PNGs with transparency, up to 4 MiB each and 2048 × 2048 pixels, aspect ratio up to 8:1. Optional glow.png must match the emblem dimensions. Its alpha specifies where to add the accent. Without it, partially transparent edges provide the glow. Leave room for the halo inside the image. A white core with a separate alpha mask gives the clearest recoloring. Width includes transparent padding for imports. The built-in logo retains its legacy visible-width convention.

The executable embeds [the eight presets](../assets/skins.json) and a shared compiled ROG mask. [Reference packages](../skins) have example-prefixed IDs for importing alongside the originals. Regenerate them and Jade with `cargo run --release --example export` on the build host. Keep artwork rights and attribution with any skins you distribute.
