EXERCISM RUST — TEST PROGRESS
Found 20 exercise projects.

[ 1/20] Testing acronym                 ... PASS        10 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=-----------------------------] 1/20 (5.0%)
       Completed: [=-----------------------------] 1/20 (5.0%)

[ 2/20] Testing all-your-base           ... PASS        17 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [===---------------------------] 2/20 (10.0%)
       Completed: [===---------------------------] 2/20 (10.0%)

[ 3/20] Testing alphametics             ... ERROR        0 passed |   0 failed |   0 ignored | 0.06s
       Checked:   [====--------------------------] 3/20 (15.0%)
       Completed: [===---------------------------] 2/20 (10.0%)

--- alphametics: Cargo diagnostics ---
   Compiling alphametics v0.1.0 (/home/maurylji/exercism/rust/alphametics)
error[E0308]: mismatched types
 --> src/lib.rs:3:30
  |
3 | pub fn solve(input: &str) -> Option<HashMap<char, u8>> {
  |        -----                 ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<HashMap<char, u8>>`, found `()`
  |        |
  |        implicitly returns `()` as its body has no tail or `return` expression
  |
  = note:   expected enum `Option<HashMap<char, u8>>`
          found unit type `()`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `alphametics` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `alphametics` (lib test) due to 1 previous error

[ 4/20] Testing anagram                 ... PASS        18 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [======------------------------] 4/20 (20.0%)
       Completed: [====--------------------------] 3/20 (15.0%)

[ 5/20] Testing binary-search           ... PASS        11 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=======-----------------------] 5/20 (25.0%)
       Completed: [======------------------------] 4/20 (20.0%)

[ 6/20] Testing bowling                 ... PASS        32 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=========---------------------] 6/20 (30.0%)
       Completed: [=======-----------------------] 5/20 (25.0%)

[ 7/20] Testing clock                   ... PASS        52 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [==========--------------------] 7/20 (35.0%)
       Completed: [=========---------------------] 6/20 (30.0%)

[ 8/20] Testing etl                     ... PASS         4 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [============------------------] 8/20 (40.0%)
       Completed: [==========--------------------] 7/20 (35.0%)

[ 9/20] Testing flower-field            ... PASS        13 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=============-----------------] 9/20 (45.0%)
       Completed: [============------------------] 8/20 (40.0%)

[10/20] Testing grade-school            ... PASS        10 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [===============---------------] 10/20 (50.0%)
       Completed: [=============-----------------] 9/20 (45.0%)

[11/20] Testing grains                  ... PASS        10 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [================--------------] 11/20 (55.0%)
       Completed: [===============---------------] 10/20 (50.0%)

[12/20] Testing leap                    ... PASS         9 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [==================------------] 12/20 (60.0%)
       Completed: [================--------------] 11/20 (55.0%)

[13/20] Testing luhn                    ... PASS        20 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [===================-----------] 13/20 (65.0%)
       Completed: [==================------------] 12/20 (60.0%)

[14/20] Testing matching-brackets       ... PASS        20 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=====================---------] 14/20 (70.0%)
       Completed: [===================-----------] 13/20 (65.0%)

[15/20] Testing nth-prime               ... PASS         4 passed |   0 failed |   0 ignored | 2.56s
       Checked:   [======================--------] 15/20 (75.0%)
       Completed: [=====================---------] 14/20 (70.0%)

[16/20] Testing prime-factors           ... PASS        12 passed |   0 failed |   0 ignored | 0.42s
       Checked:   [========================------] 16/20 (80.0%)
       Completed: [======================--------] 15/20 (75.0%)

[17/20] Testing reverse-string          ... PASS         7 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [=========================-----] 17/20 (85.0%)
       Completed: [========================------] 16/20 (80.0%)

[18/20] Testing space-age               ... PASS         8 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [===========================---] 18/20 (90.0%)
       Completed: [=========================-----] 17/20 (85.0%)

[19/20] Testing sublist                 ... PASS        18 passed |   0 failed |   0 ignored | 0.02s
       Checked:   [============================--] 19/20 (95.0%)
       Completed: [===========================---] 18/20 (90.0%)

[20/20] Testing sum-of-multiples        ... PASS        16 passed |   0 failed |   0 ignored | 0.03s
       Checked:   [==============================] 20/20 (100.0%)
       Completed: [============================--] 19/20 (95.0%)

==================== SUMMARY ====================
Local exercises: [============================--] 19/20 (95.0%)
Completed exercises:   19
Incomplete exercises:  1
Individual tests:      291 passed, 0 failed, 0 ignored
Total elapsed time:    3.39s
Needs attention:       alphametics
