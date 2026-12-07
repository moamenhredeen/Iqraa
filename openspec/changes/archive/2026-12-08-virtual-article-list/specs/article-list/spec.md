# Spec Delta

## ADDED Requirements

### Requirement: Scrolling without a scrollbar
The article list SHALL NOT show a scrollbar, neither on hover nor while scrolling. The list SHALL still scroll with the mouse wheel and the touchpad. Keyboard navigation SHALL keep the selected row visible as before. Rows SHALL use the full width between the window's side insets.

#### Scenario: Hovering a long list
- **WHEN** the pointer is over a list that is longer than the window
- **THEN** no scrollbar is shown

#### Scenario: Wheel scrolling
- **WHEN** the user turns the mouse wheel over a list that is longer than the window
- **THEN** the list scrolls, and the selection does not change

### Requirement: Responsive long lists
Scrolling, moving the selection, hovering rows and opening overlays SHALL respond as quickly with a full list of 500 articles as with a few. The work done per update SHALL depend on the number of visible rows, not on the number of listed articles. Scrolling SHALL NOT show blank areas where rows should be.

#### Scenario: Full list
- **WHEN** the list shows 500 articles
- **THEN** moving the selection with `j` and `k`, hovering rows and opening the command palette respond without a noticeable delay, as they do with 20 articles

#### Scenario: Fast scrolling
- **WHEN** the user scrolls quickly through the list with the mouse wheel or touchpad
- **THEN** every visible part of the list shows rows, with no empty gaps

## REMOVED Requirements

### Requirement: Unobtrusive scrollbar
**Reason**: In a keyboard-driven list the scrollbar carried little information. The status bar shows the selected position, and the thumb was too small to aim with.
**Migration**: Scroll with the wheel or touchpad, or move with `j`/`k`/`g`/`G`. See "Scrolling without a scrollbar".
