# Scan a password QR

Use the **camera icon beside the password field** to scan a password into a new
imported password or an existing imported password's edit form. Generated
passwords remain locked to their derivation. Archived passwords have no camera
or password-edit action. This feature does not add password QR display.

A successful scan replaces only the password draft and masks it, even if the
eye was previously open. Label, account, color and item type do not change.
Tap **Save** to persist the draft. Back discards it; an existing saved password
stays unchanged until Save. Scanner cancellation, errors and unsupported data
leave the draft and form context unchanged. Failed scans show the existing
generic “QR Code Not Recognized” dialog; oversized input is rejected, not clipped.

Only a raw QR with nonempty, valid UTF-8 is accepted. The limit is **100 Unicode
scalar values**, matching the existing password editor, not 100 bytes or visible
graphemes. Spaces, punctuation, Unicode and controls are preserved exactly.
The existing field/storage validator restricts only emptiness, so scanning adds
no control-character filter. Some controls cannot be entered or seen with the
keyboard; use dummy data to test the receiving application. There is no trimming,
normalization, lossy decoding, URI interpretation or credential-format parsing.
Non-UTF-8 binary data, UR payloads and unexpected scanner button results are
rejected. Native cancellation and an absent result are treated as cancellation.

The result goes directly back to the calling form, not a global scanned-secret
property, pending item, universal QR handler or stored record. It has the same
draft lifetime as typed input. Scanning does not change the existing seed/Nostr
import flow or global QR matching rules and needs no new permission. Storage,
derivation, backup and the master key are unchanged.

Show the QR only on a trusted offline source. The source screen, camera and
nearby people can expose it. Avoid online QR generators, real passwords in test
tools, screenshots and clipboard history/sync. Scan with dummy text first to
check spaces, Unicode and punctuation. The QR is not encrypted.

## Verification and installation limits

Dummy-only unit tests cover exact UTF-8 (including spaces and controls),
100/101-character boundaries with ASCII and multibyte text, empty/non-UTF-8/UR
rejection, scanner errors, cancellation and unsupported buttons. Supplementary
source checks cover local draft assignments, masking and the imported/edit-only
camera guard. These tests do not prove rendered layout or event dispatch.
Runtime form retention, save/back behavior, masking after an eye reveal, camera
decoding and layout/touch targets still require runtime testing. No device or live
simulator validation is implied by source inspection or unit tests.

The only shared-widget change makes TitledInput's existing show-password property
two-way so a form can reset the inner eye state when replacing a draft.

The existing manifest requests `os/security.GetSeed`, which is Foundation-only.
This change does not alter permissions, app identity, firmware policy or signing.
A separately signed app cannot be assumed to replace Foundation's Vault, receive
that permission, or inherit existing Vault storage. Installation, signing,
flashing, device access and data migration require separate authorization and
supported tooling; this implementation performs none of them.
