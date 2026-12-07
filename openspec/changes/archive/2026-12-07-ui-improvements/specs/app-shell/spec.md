# Spec Delta

## ADDED Requirements

### Requirement: Minimum window size
The main window SHALL NOT be resizable below 480 × 320 px, so the title bar and list columns never overlap.

#### Scenario: Resize too small
- **WHEN** the user drags the window edge to make it narrower than 480 px
- **THEN** the window stops shrinking at 480 px
