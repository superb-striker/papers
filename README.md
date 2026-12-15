# ![papers-logo] Document Viewer

Papers is a document viewer capable of displaying multiple and single
page document formats like PDF and DejaVu.  For more general
information about Papers and how to get started, please visit
[https://welcome.gnome.org/app/Papers](https://welcome.gnome.org/app/Papers)

## Additions

This fork adds streamlined text highlighting and color management features:

* **Real text highlighting (`Ctrl+H`):** Toggles a dedicated text highlight mode where dragging creates native PDF text markup highlights instead of freehand ink strokes. Includes a custom color-tinted angled highlighter cursor (locked across pages while selecting), a live translucent color preview while dragging, and softened highlight colors that keep underlying text crisp. The unused stroke-size button is hidden while highlighting.
* **Color-switching shortcuts (`1`–`7`):** Press `1`–`6` (or `7` for black when using the pencil) while an annotation editing tool is active to switch colors immediately without opening a popover. Key bindings respect the active color legend order and ignore input while typing in text fields.
* **Color Legend (`Ctrl+Shift+L` or menu → *Color Legend…*):** Opens a unified dialog with **Document** and **Global** tabs to assign custom labels to each color. Editing labels or order on the **Document** tab saves a per-document override (with a **Reset to Global** button); otherwise, the global legend is reused. Colors can be reordered by dragging their handles, which updates their associated number keys.

## Installation

Papers is licensed under the [GPLv2][license], get it on Flathub!

[![flatpak]](https://flathub.org/apps/details/org.gnome.Papers)

## Reporting and Development

If you experience issues with Papers, check out the [reporting tips](TESTING.md).
Developers should make sure to read the [contributing](CONTRIBUTING.md)
guidelines, before starting to work on any changes.

### Papers Requirements

* [GNOME Platform libraries][gnome]
* [Poppler for PDF viewing][poppler]

### Papers Optional Backend Libraries

* [DjVuLibre for DjVu viewing][djvulibre]
* [Archive library for Comic Book Resources (CBR) viewing][comics]
* [LibTiff for Multipage TIFF viewing][tiff]

[gnome]: https://www.gnome.org/
[poppler]: https://poppler.freedesktop.org/
[djvulibre]: https://djvu.sourceforge.net/
[comics]: https://libarchive.org/
[tiff]: https://libtiff.gitlab.io/libtiff/
[license]: COPYING
[papers-logo]: data/icons/scalable/apps/org.gnome.Papers.svg
[flatpak]: https://flathub.org/api/badge?svg&locale=en

## Documentation

The documentation for the libraries can be found online.

* [libppsview](https://gnome.pages.gitlab.gnome.org/papers/view/)
* [libppsdocument](https://gnome.pages.gitlab.gnome.org/papers/document/)

## Code of Conduct

When interacting with the project, the [GNOME Code Of Conduct](https://conduct.gnome.org/) applies.
