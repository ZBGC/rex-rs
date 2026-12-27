# Run demo/record.sh, which starts an isolated Rex server first.
Output demo/pet.gif
Set Shell bash
Set FontSize 22
Set Width 1000
Set Height 480
Set Padding 24
Set TypingSpeed 35ms
Set Theme "Catppuccin Mocha"

Type `pet install $DEMO_CONFIG` Enter
Sleep 1s
Type `echo 'require("rex_pet").setup()' >> $DEMO_CONFIG/init.lua` Enter
Sleep 500ms
Type "rex config reload && sleep 1" Enter
Sleep 2s
Type "rex block new --label pet dev.rexrs.pet" Enter
Sleep 2s

# Rex draws a block once something views it or sends it input, so these key presses also
# start the drawing.
Hide
Type "(for wait in 1.5 5 4; do sleep $wait; rex send-key -b pet space; done &); clear" Enter
Sleep 200ms
Show
Type "watch-block pet 12" Enter
Sleep 12s
