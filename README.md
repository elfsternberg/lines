# lines - extract specific lines from a file

![Language: Rust](https://img.shields.io/badge/language-Rust-green)
![Topic: Study](https://img.shields.io/badge/topic-Study-red)
#[Topic: Command-Line Tools](https://img.shields.io/badge/topic-CLI-green)

`lines` is a simple program that takes a collection of line numbers, or sequences of line numbers,
and prints them to the console.  

Prior to the existence of `lines`, your choices were: some awkward combination of `head` or `tail`,
or using a more powerful tool like `sed` or `awk`, for example:

``` shell
$ awk 'NR=5 || NR=12' file.txt  # Prints the 5th and 12th lines
$ sed -n '5p;12p' file.txt      # Prints the 5th and 12th lines
```

I wanted something more straightforward, more "do one thing and do it well," more, well, *unixy*.
`lines` is about as straightforward as it gets:

``` shell
$ lines -5 file.txt     # Prints the fifth line
$ lines -5,12 file.txt  # Prints the fifth and 12th lines
$ lines -5:12,18:20     # Prints lines 5 through 12 (inclusive) and lines 18 through 20 (inclusive)
$ lines -5+7,18+2       # Prints lines 5 through 12 and lines 18 through 20
```


## Disclaimer

No AI was used to write this code, although wherever Github's Copilot gave out useful advice, I have
taken it.

## License

The Rust code here came out of my fingers. It's my implementation of `uniq` from Ken Youens-Clark's
book combined with some insights from the Rust coreutils, but that's just what learning is about.
This implementation is licensed under the [MIT license](./docs/LICENSE-MIT.md), a copy of which is
included in the docs folder.

Contributing to this code requires that you also read and honor a [Code of
Conduct](./docs/CODE_OF_CONDUCT.md), the summary of which is "Don't be a jerk."
  
