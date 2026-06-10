# VHS demo script — regenerate with: vhs demo.tape
# https://github.com/charmbracelet/vhs

Output demo.gif

Set FontSize 16
Set Width 1100
Set Height 650
Set Padding 12
Set Theme "Catppuccin Mocha"

Hide
Type "./target/release/rust-tui-dashboard"
Enter
Sleep 1s
Show

# Watch the metrics animate with the Metrics pane focused
Sleep 2.5s

# Switch focus to the Tasks pane (border highlight + footer hints change)
Tab
Sleep 1.5s

# Navigate the task list and toggle a couple of items
Down
Sleep 600ms
Down
Sleep 600ms
Space
Sleep 1s
Down
Sleep 600ms
Space
Sleep 1.5s

# Back to the Metrics pane, let the sparkline run
Tab
Sleep 2.5s

Hide
Type "q"
