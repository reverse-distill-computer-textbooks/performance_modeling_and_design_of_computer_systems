# Performance Modeling and Design of Computer Systems

Original study notes for Mor Harchol-Balter’s *Performance Modeling and Design of Computer Systems: Queueing Theory in Action*, Cambridge University Press (2013; ISBN 978-1-107-02750-3, [edition DOI](https://doi.org/10.1017/CBO9781139226424)). All 33 chapters and 298 numbered sections/subsections follow the [official print contents](https://assets.cambridge.org/97811070/27503/toc/9781107027503_toc.pdf). See the [author’s site](https://www.cs.cmu.edu/~harchol/PerformanceModeling/book.html) for official companion resources.

- [Start here](start.md) for reading paths and labs.
- [Chapter index](CHAPTERS.md) for the Markdown files.
- The intended Pages URL is [the textbook reader](https://reverse-distill-computer-textbooks.github.io/performance_modeling_and_design_of_computer_systems/). The current private commit does not enable a deployment. Run the local reader below; it uses pinned CDN assets for Markdown sanitization/rendering and syntax highlighting, and falls back to unhighlighted source links if highlighting is unavailable.

## Run locally

From the repository root, using Python 3.10+ and stable Rust:

```sh
python3 -m http.server 8000
# Open http://localhost:8000/ in your browser.
```

```sh
python3 examples/closed_network.py
python3 examples/scheduling.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/closed_network.rs -o /tmp/closed-network
rustc --edition=2021 examples/scheduling.rs -o /tmp/scheduling
/tmp/closed-network
/tmp/scheduling
rustc --edition=2021 --test examples/closed_network.rs -o /tmp/test-closed-network
rustc --edition=2021 --test examples/scheduling.rs -o /tmp/test-scheduling
/tmp/test-closed-network
/tmp/test-scheduling
```

The lab code uses only standard libraries. The included license applies to the original companion, not the Cambridge textbook, which is not redistributed here.
