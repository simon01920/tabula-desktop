//! Spell-check trial. `--spell-worker` is the worker process; everything else drives it.
mod bench;
mod driver;
mod worker;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // first of all, as the app will have to do it: before anything else can start
    if args.first().is_some_and(|a| a == driver::WORKER_ARG) {
        return worker::run();
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["pack"] => bench::pack_all(),
        ["quality", lang] => bench::quality(lang),
        ["speed", lang] => bench::speed(lang),
        ["hostile"] => bench::hostile(),
        ["refused", lang] => bench::refused(lang),
        ["ask", lang, ref words @ ..] => bench::ask(lang, words),
        ["steady", lang] => bench::steady(lang),
        ["search", lang] => bench::search(lang),
        _ => eprintln!(
            "usage, from spikes/spell: spell-spike pack | hostile | (quality | speed | steady | search) <language> | refused <language> < words | ask <language> <word>..."
        ),
    }
}
