Feature: Dialogue
    Scenario: Dialogue is loaded
        Given an arcweave file called dialogue_act.json,
        When we extract the dialogue called 'Dialogue Test',
        Then the dialogue has 3 lines of text,
        And the speaker of line 1 is 'Jay' with text 'This is testing text.'.
        And the speaker of line 2 is 'Iye' with text 'This one is really long and probably goes off the screen if we don't have text wrapping or formatting or anything like that. Also it will take some time to print out once we're going one character at a time. Characters as in letters in a word though, not characters like us!'.
        And the speaker of line 3 is 'Jay' with text 'Wow, you said a lot!'.
        And line 1 has character image 'PC1.png'.
        And line 2 has character image 'PC2.png'.
        And line 3 has character image 'PC1.png'.
