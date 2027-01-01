// SPDX-License-Identifier: AGPL-3.0-only
//! What each pack is made of. A language is here only after a trial of its own (spikes/spell/REPORT.md): Hungarian failed.

/// How the published files become UTF-8.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Encoding {
    Utf8,
    Latin1,
}

pub struct Source {
    /// Behind the base address.
    pub path: &'static str,
    /// In the pack. The two dictionary files are named here too.
    pub name: &'static str,
    pub sha256: &'static str,
}

pub struct Recipe {
    pub language: &'static str,
    /// The upstream version, and behind `-` a number of our own that grows when we change something.
    pub version: &'static str,
    pub licence: &'static str,
    /// For people.
    pub source: &'static str,
    pub base: &'static str,
    pub encoding: Encoding,
    /// The repair file in `repair/`, its text, and its explanation.
    pub repair: Option<(&'static str, &'static str, &'static str)>,
    /// Who changed what, and when: every licence here asks for it.
    pub changes: &'static str,
    pub files: &'static [Source],
}

pub const RECIPES: &[Recipe] = &[
    Recipe {
        language: "sk",
        version: "2.4.9-1",
        licence: "MPL-2.0",
        source: "https://github.com/sk-spell/hunspell-sk/tree/ee4ffc39c1955411293dc0cf6263daa344fd18a4",
        base: "https://raw.githubusercontent.com/sk-spell/hunspell-sk/ee4ffc39c1955411293dc0cf6263daa344fd18a4/",
        encoding: Encoding::Utf8,
        repair: Some((
            "sk",
            include_str!("../repair/sk/repair.txt"),
            include_str!("../repair/sk/README.md"),
        )),
        changes: "Based on hunspell-sk v2.4.9, commit ee4ffc3. Changed by Tabula on 2027-01-01: see repair.txt and repair.md.",
        files: &[
            Source {
                path: "sk_SK.aff",
                name: "sk.aff",
                sha256: "7170b067475451eeb7d3667efb7329dc0384235fe8484aafeb251c3cb08a5931",
            },
            Source {
                path: "sk_SK.dic",
                name: "sk.dic",
                sha256: "016ef83c107661d259e7c60989328952fabc0920a550388bd621fbfdc87d2bf8",
            },
            Source {
                path: "LICENSE",
                name: "LICENSE.txt",
                sha256: "1f256ecad192880510e84ad60474eab7589218784b9a50bc7ceee34c2b91f1d5",
            },
            Source {
                path: "doc/Copyright",
                name: "Copyright.txt",
                sha256: "04903300e57a64a9967f85cdc65038470165b56bd34843e161f89d1fb9bcc0cd",
            },
            Source {
                path: "doc/AUTHORS",
                name: "AUTHORS.txt",
                sha256: "1dac3e265cfe40f042e92ab151d68f2c1415c3e3c7dfea7529ef37532e1319e0",
            },
        ],
    },
    Recipe {
        language: "cs",
        version: "2021.07.28-1",
        licence: "GPL (GNU/GPL, no version named)",
        source: "https://github.com/LibreOffice/dictionaries/tree/b3a1c0be50d1ad0b404070124463fb4af90bbe39/cs_CZ",
        base: "https://raw.githubusercontent.com/LibreOffice/dictionaries/b3a1c0be50d1ad0b404070124463fb4af90bbe39/cs_CZ/",
        encoding: Encoding::Utf8,
        repair: None,
        changes: "The files cs.aff and cs.dic are unchanged copies of cs_CZ.aff and cs_CZ.dic. The licence text is in README_cs.txt, \"Příloha A\".",
        files: &[
            Source {
                path: "cs_CZ.aff",
                name: "cs.aff",
                sha256: "7ecb20620ecd46ebd9c36f3f33e69dd4eda385cba5b2bb4e6bc396d910e297f7",
            },
            Source {
                path: "cs_CZ.dic",
                name: "cs.dic",
                sha256: "d8e8c88c006fdae72dac8c85df11b0c99a773e05a4ab0fcbe92244876668ca74",
            },
            Source {
                path: "README_cs.txt",
                name: "README_cs.txt",
                sha256: "24d1d07409b62e8e6f0ee114991d4749d3e97b05ea19feca835916af67312720",
            },
            Source {
                path: "README_en.txt",
                name: "README_en.txt",
                sha256: "0fe6d017aa91ffb58146d19160f8207900cc0c49d5fffef0b1a7d3a364cb29bd",
            },
        ],
    },
    Recipe {
        language: "de",
        version: "20170109-1",
        licence: "GPL-2.0 or GPL-3.0",
        source: "https://github.com/LibreOffice/dictionaries/tree/31bc2a1104a1cd175f900902f994c76dea35c763/de",
        base: "https://raw.githubusercontent.com/LibreOffice/dictionaries/31bc2a1104a1cd175f900902f994c76dea35c763/de/",
        encoding: Encoding::Latin1,
        repair: None,
        changes: "Based on igerman98 20161207 with frami 20170109, as LibreOffice publishes it. Changed by Tabula on 2027-01-01: de.aff and de.dic were converted from ISO 8859-1 to UTF-8, and the SET line says so. Nothing else.",
        files: &[
            Source {
                path: "de_DE_frami.aff",
                name: "de.aff",
                sha256: "646bf3333ac69c23e9d794533ee5241d6f755c359e8fe10a648f87613743d594",
            },
            Source {
                path: "de_DE_frami.dic",
                name: "de.dic",
                sha256: "4ca3c958b0e5545910999bc246f668840bf8ede3df8e5e6790d05edd5a586c38",
            },
            Source {
                path: "COPYING_GPLv2",
                name: "COPYING_GPLv2.txt",
                sha256: "e7431ac20e815b6797369e802f9e4bb1b0082485060d8b096235f035d741bd89",
            },
            Source {
                path: "COPYING_GPLv3",
                name: "COPYING_GPLv3.txt",
                sha256: "8ceb4b9ee5adedde47b31e975c1d90c73ad27b6b165a1dcd80c7c545eb65b903",
            },
            Source {
                path: "README_de_DE_frami.txt",
                name: "README_de_DE_frami.txt",
                sha256: "c141f4f79c428b7348b5012836f4ad3db4d124f288f15effc22696dc876512ae",
            },
            Source {
                path: "README_extension_owner.txt",
                name: "README_extension_owner.txt",
                sha256: "7662cbc363fdee12bc03a5295148587bb76923c121792a401115e654fea37b5c",
            },
        ],
    },
];
