# Showcase

Every image is real program output, generated offline with no network and no keys.

```sh
docs/showcase/make-screenshots.sh           # both stages
docs/showcase/make-screenshots.sh --text    # run the commands (needs cargo)
docs/showcase/make-screenshots.sh --render  # SVG and PNG (needs rsvg-convert, from librsvg)
```

## Some of the search endpoints, listed offline

```sh
cargo run -q -- endpoints | grep 'search spending' | tr -s ' ' | cut -d' ' -f1-4 | head -12
```

![Some of the search endpoints, listed offline](showcase/endpoints.png)
