# lines - extract specific lines from a file

![Language: Rust](https://img.shields.io/badge/language-Rust-green)
![Topic: Study](https://img.shields.io/badge/topic-Study-red)
![Topic: Command-Line Tools](https://img.shields.io/badge/topic-CLI-green)

`lines` is a simple program that takes a collection of line numbers, or sequences of line numbers,
and prints them to the console.  

Prior to the existence of `lines`, your choices were: some awkward combination of `head` or `tail`,
or using a more powerful tool like `sed` or `awk`, for example:

``` shell
$ awk 'NR==5 || NR==12' file.txt  # Prints the 5th and 12th lines
$ sed -n '5p;12p' file.txt      # Prints the 5th and 12th lines
```

I wanted something more straightforward, more "do one thing and do it well," more, well, *unixy*.
`lines` is about as straightforward as it gets:

``` shell
$ lines -5 file.txt           # Prints the fifth line
$ lines -5,12 file.txt        # Prints the fifth and 12th lines
$ lines -5:12,18:20 file.txt  # Prints lines 5 through 12 (inclusive) and lines 18 through 20 (inclusive)
$ lines -5+7,18+2 file.txt    # Prints lines 5 through 12 and lines 18 through 20
```

Regardless of the order of arguments on the command line, the lines will be output in the order they
appear in the file. `-n 8,5` will print line 5, then line 8.

Running `lines` with no arguments is basically just `cat`: it will output the whole file.

If it has specific line numbers, it will exit when the last line specified has been read, so `lines
-5` on a million-line file will exit after reading the sixth line.

## Options

- `-n 10`: Print out the 10th line of a file.
- `-n 10:20`: Print out lines 10 through 20 of a file (inclusive). Note: this is 11 lines.
- `-n 10+9`: Print out lines 10 through 19 of a file (inclusive). Note: this is 10 lines.
- `-z`: Input and output uses nulls instead of newlines as line separators.
- `-p`: Normally, the line-number comparison is over the whole input stream. This argument changes
  that to a per-file basis. For example, `-p -n 4` will print out the fourth line of each file.

## Disclaimer

I typed in every line in this repository, but every search for documentation included some AI advice
(and I often can't tell sometimes if a website was written by one of them these days). Some of that
advice was useful, and where it was useful I have taken it. I intended this, after all, to be a
learning experience.

## License

The Rust code here came out of my fingers. It's my implementation of `uniq` from Ken Youens-Clark's
book combined with some insights from the Rust coreutils, but that's just what learning is about.
This implementation is licensed under the [MIT license](./docs/LICENSE-MIT.md), a copy of which is
included in the docs folder.

Contributing to this code requires that you also read and honor a [Code of
Conduct](./docs/CODE_OF_CONDUCT.md), the summary of which is "Don't be a jerk."
  
