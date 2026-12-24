# Embedded timezone data

IANA 2026f, compiled TZif data from the Python/PSF tzdata 2026.6 data-only wheel.
Runtime uses Rust Jiff's explicit TZif parser; Python and the operating system's
timezone database are not used. Names are exact and case sensitive.

Source: https://pypi.org/project/tzdata/2026.6/

Wheel SHA-256: `0a10eec6e13ef16b627fabed9a5f2ba61a62b1c67f327305f4e7e412a70b4aec`.

Embedded data SHA-256: `9099e563f4090ac4b9a2dea8d7268d5322bce3bd724b6d6090e30bbbf217645f` (207069 bytes, 598 names, 345 distinct slices).

Input manifest SHA-256: `734b302ff641f2784d714187ab80f3cb8a95ead0c8d27bc22561af9668ac2ced`.

The upstream package licenses are retained verbatim in LICENSE and LICENSE-APACHE.
IANA's timezone data has its own public-domain notices and exceptions; upstream
provenance: https://data.iana.org/time-zones/tzdb-2026f/LICENSE

Regenerate offline with scripts/generate-tzdb.py; --check verifies the outputs.
The frozen input and per-zone hashes are in spikes/scheduling-tz/assets/manifest.json.
Updating these data requires reviewing future schedule interpretations and re-running
calendar tests. This snapshot is not a promise about future legislative changes.
