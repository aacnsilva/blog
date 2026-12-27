use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const POSTS: &[(&str, &str, &str)] = &[
    (
        "How AL interfaces might finally grow without a version bump",
        "/how-al-interfaces-might-finally-grow-without-a-version-bump/",
        "18 Sep, 2026",
    ),
    (
        "AL does not short-circuit — and that is why my first Microsoft PR exists",
        "/al-does-not-short-circuit-and-that-is-why-my-first-microsoft-pr-exists/",
        "04 Sep, 2026",
    ),
    (
        "Beyond VS Code: Microsoft’s AL LSP Opens Business Central Development to Agents and New Editors",
        "/beyond-vs-code-microsofts-al-lsp-opens-business-central-development-to-agents-and-new-editors/",
        "26 May, 2026",
    ),
    (
        "Agentic programming for Business Central with AL, VS Code, and Copilot",
        "/agentic-programming-for-business-central-with-al-vs-code-and-copilot/",
        "20 May, 2026",
    ),
    (
        "My Business Central dev workflow with Glaze WM and AI agents",
        "/my-business-central-dev-workflow-with-glaze-wm-and-ai-agents/",
        "14 Mar, 2026",
    ),
    (
        "Business Central AL tools with Claude Code and Codex",
        "/business-central-al-tools-with-claude-code-and-codex/",
        "09 Mar, 2026",
    ),
    (
        "Full-text search in Business Central",
        "/full-text-search-in-business-central/",
        "19 Jul, 2025",
    ),
    (
        "Variant Type Inference in Business Central",
        "/variant-type-inference-in-business-central/",
        "27 Jun, 2025",
    ),
    (
        "Keyboard Shortcuts in Business Central",
        "/keyboard-shortcuts-in-business-central/",
        "27 Jun, 2025",
    ),
    (
        "What are events in Business Central",
        "/what-are-events-in-business-central/",
        "29 Mar, 2020",
    ),
];

#[test]
fn site_contract() {
    let output = target_dir("contract-rust");
    run(
        env!("CARGO_BIN_EXE_aacnsilva-blog"),
        &["--output", output.to_str().unwrap()],
    );

    assert_site_contract(&output, true);
    assert_rust_design_contract(&output);
    assert_unlisted_privacy_page(&output);
    assert_justa_fair_split_landing(&output);
}

fn assert_site_contract(root: &Path, require_blog_archive_page: bool) {
    assert_required_files_exist(root);
    assert_navigation_and_core_pages(root);
    assert_blog_index(root, require_blog_archive_page);
    assert_post_pages(root);
    assert_feeds_and_discovery_files(root);
}

fn assert_required_files_exist(root: &Path) {
    let required = [
        "index.html",
        "about/index.html",
        "blog/index.html",
        "resume/index.html",
        "404.html",
        "robots.txt",
        ".nojekyll",
        "sitemap.xml",
        "index.xml",
        "favicon.ico",
        "images/favicon-16x16.png",
        "images/favicon-32x32.png",
        "images/share.png",
        "images/al-interface-evolution-bc29-preview.svg",
        "images/al-interface-evolution-bc29-preview-dark.svg",
        "cv/index.html",
        "cv/styles.css",
        "cv/script.js",
        "cv/myPhoto.jpeg",
        "joora/privacy/index.html",
        "justa/index.html",
        "justa/wordmark.png",
        "justa/appicon.png",
        "justa/privacy/index.html",
        "justa/ask/index.html",
    ];

    for file in required {
        assert!(
            root.join(file).exists(),
            "{} should exist",
            root.join(file).display()
        );
    }

    assert_well_formed_xml(root, "images/al-interface-evolution-bc29-preview.svg");
    assert_well_formed_xml(root, "images/al-interface-evolution-bc29-preview-dark.svg");

    for (_, path, _) in POSTS {
        assert!(
            root.join(path.trim_matches('/'))
                .join("index.html")
                .exists()
        );
    }
}

fn assert_navigation_and_core_pages(root: &Path) {
    let home = read(root, "index.html");
    assert!(home.contains("<a href=\"/\" class=\"brand\">António Silva</a>"));
    assert!(home.contains("<a href=\"/blog/\">Writing</a>\n\n<a href=\"/about/\">About</a>"));
    assert!(!home.contains("<a href=\"/resume/\">Resume</a>"));
    assert_home_landing(&home);
    assert!(!home.contains("/justa/privacy"));
    assert!(!home.contains("/joora/privacy"));
    assert!(!home.contains("Joora"));

    let about = read(root, "about/index.html");
    assert!(about.contains("About me"));
    assert!(about.contains(
        "Senior Software Engineer moving into applied AI, with a background in ERP and backend systems"
    ));
    assert!(about.contains("Claude Academy badges"));
    assert!(about.contains("11 years"));
    assert!(about.contains("mailto:antoniosilva1017@gmail.com"));

    let resume = read(root, "resume/index.html");
    assert!(resume.contains("Senior Software Engineer"));
    assert!(resume.contains("id=\"about\""));
    assert!(resume.contains("id=\"skills\""));
    assert!(resume.contains("LS Retail"));
}

/// The home page leads with the headline, then the featured projects, then the latest posts.
fn assert_home_landing(home: &str) {
    assert!(home.contains("<title>António&#39;s DevLog</title>"));
    assert!(home.contains("<h1>All things AI. Software that works.</h1>"));

    let doors = [
        ("/justa/", "Justa"),
        ("https://music.aacnsilva.com/", "Music"),
        ("https://racing.aacnsilva.com/", "Racing"),
        ("https://ensino.aacnsilva.com/", "Ensino"),
    ];
    let mut last_position = home.find("<h1>").expect("home has a headline");
    for (url, name) in doors {
        let position = home
            .find(&format!("<a class=\"door\" href=\"{url}\""))
            .unwrap_or_else(|| panic!("home should have a panel linking to {url}"));
        assert!(position > last_position, "{name} panel is out of order");
        last_position = position;
        assert!(home.contains(&format!("<span class=\"door__name\">{name}</span>")));
    }
    // Betting on a personal site needs the disclaimer next to it.
    assert!(home.contains("No real money"));

    let latest = home
        .find("<ul class=\"latest-posts\">")
        .expect("home lists the latest posts");
    assert!(latest > last_position, "writing comes after the projects");
    assert!(home.contains("<a href=\"/blog/\">All 14 posts →</a>"));
    // Only the six newest posts; the archive has the rest.
    let list = &home[latest..];
    let list = &list[..list.find("</ul>").expect("latest posts list closes")];
    assert_eq!(list.matches("<li>").count(), 6);
    assert!(list.contains("Evaluating the Justa agent"));
    assert!(!home.contains("What are events in Business Central"));
}

fn assert_blog_index(root: &Path, require_blog_archive_page: bool) {
    if require_blog_archive_page {
        assert_blog_listing(root, "blog/index.html");
    }
}

fn assert_blog_listing(root: &Path, relative: &str) {
    let blog = read(root, relative);
    assert!(blog.contains("<ul class=\"blog-posts\">"));

    let mut last_position = 0;
    for (title, path, date) in POSTS {
        let position = blog
            .find(title)
            .unwrap_or_else(|| panic!("blog index should contain {title}"));
        assert!(
            position >= last_position,
            "{title} should be in descending date order"
        );
        last_position = position;
        assert!(blog.contains(path), "blog index should link to {path}");
        assert!(blog.contains(date), "blog index should display {date}");
    }
}

fn assert_post_pages(root: &Path) {
    for (title, path, date) in POSTS {
        let html = read(root, &format!("{}index.html", path.trim_start_matches('/')));
        assert!(html.contains(&format!("<h1>{title}</h1>")));
        assert!(html.contains(date));
        assert!(html.contains("<div class=\"content\">"));
        assert!(html.contains("article:published_time"));
    }

    let events = read(root, "what-are-events-in-business-central/index.html");
    assert!(events.contains("<blockquote>"));
    assert!(events.contains("<table>"));
    assert!(events.contains("id=\"explanation\""));
    assert!(events.contains("class=\"language-al\""));
    assert!(
        events.contains("https://aacnsilva.wordpress.com/wp-content/uploads/2020/03/image-4.png")
    );
    assert!(events.contains("Next Post"));

    let search = read(root, "full-text-search-in-business-central/index.html");
    assert!(search.contains("Full-text search input"));
    assert!(search.contains("<table>"));

    let previous_newest = read(
        root,
        "al-does-not-short-circuit-and-that-is-why-my-first-microsoft-pr-exists/index.html",
    );
    assert!(previous_newest.contains("Next Post"));
    assert!(previous_newest.contains("Previous Post"));
    assert!(
        previous_newest
            .contains("href=\"/how-al-interfaces-might-finally-grow-without-a-version-bump/\"")
    );

    let justa_evals = read(root, "evaluating-the-justa-agent/index.html");
    assert!(justa_evals.contains("Previous Post"));
    assert!(
        justa_evals.contains("href=\"/your-coding-agent-takes-shortcuts-because-you-let-it/\"")
    );
    assert!(justa_evals.contains("<table>"));

    let coding_agent = read(
        root,
        "your-coding-agent-takes-shortcuts-because-you-let-it/index.html",
    );
    assert!(coding_agent.contains("Previous Post"));
    assert!(coding_agent.contains("href=\"/why-just-add-rag-still-gets-the-exam-wrong/\""));
    assert!(coding_agent.contains("href=\"/evaluating-the-justa-agent/\""));
    assert!(coding_agent.contains("src=\"/images/music-system-design.svg\""));

    let rag_exam = read(
        root,
        "why-just-add-rag-still-gets-the-exam-wrong/index.html",
    );
    assert!(rag_exam.contains("Previous Post"));
    assert!(rag_exam.contains("href=\"/an-ai-finance-assistant-without-a-server-database/\""));
    assert!(rag_exam.contains("href=\"/your-coding-agent-takes-shortcuts-because-you-let-it/\""));
    assert!(rag_exam.contains("<table>"));

    let justina = read(
        root,
        "an-ai-finance-assistant-without-a-server-database/index.html",
    );
    assert!(justina.contains("Previous Post"));
    assert!(justina.contains("<span class=\"post-nav__disabled\">Next Post"));
    assert!(justina.contains("href=\"/why-just-add-rag-still-gets-the-exam-wrong/\""));
    assert!(justina.contains("<table>"));

    let newest = read(
        root,
        "how-al-interfaces-might-finally-grow-without-a-version-bump/index.html",
    );
    assert!(newest.contains("Previous Post"));
    assert!(newest.contains("href=\"/evaluating-the-justa-agent/\""));
    assert!(newest.contains("class=\"theme-diagram\""));
    assert!(newest.contains("class=\"theme-diagram__light\""));
    assert!(newest.contains("class=\"theme-diagram__dark\""));
    assert!(newest.contains("/images/al-interface-evolution-bc29-preview.svg"));
    assert!(newest.contains("/images/al-interface-evolution-bc29-preview-dark.svg"));
    assert!(newest.contains(":root[data-theme=\"dark\"] .theme-diagram img.theme-diagram__dark"));
    assert!(newest.contains(":root[data-theme=\"light\"] .theme-diagram img.theme-diagram__light"));
    assert!(newest.contains("RequiredPending"));
    assert!(newest.contains("AS0066"));
    assert!(newest.contains("DefaultImplementation"));
    assert!(!newest.contains("I actually ship"));
}

fn assert_feeds_and_discovery_files(root: &Path) {
    let robots = read(root, "robots.txt");
    assert!(robots.contains("User-Agent: *"));
    assert!(robots.contains("Sitemap: https://aacnsilva.com/sitemap.xml"));
    assert!(!robots.contains("Disallow"));

    let sitemap = read(root, "sitemap.xml");
    assert!(sitemap.contains("<urlset"));
    for (_, path, _) in POSTS {
        assert!(sitemap.contains(&format!("https://aacnsilva.com{path}")));
    }
    assert_well_formed_xml(root, "sitemap.xml");

    let rss_path = if root.join("blog/index.xml").exists() {
        "blog/index.xml"
    } else {
        "index.xml"
    };
    let rss = read(root, rss_path);
    assert!(rss.contains("<rss"));
    for (title, path, _) in POSTS {
        assert!(rss.contains(title));
        assert!(rss.contains(&format!("https://aacnsilva.com{path}")));
    }
    assert_well_formed_xml(root, rss_path);
    assert_well_formed_xml(root, "index.xml");

    let root_rss = read(root, "index.xml");
    assert!(root_rss.contains("https://aacnsilva.com/agentic-programming-for-business-central-with-al-vs-code-and-copilot/"));
}

fn assert_well_formed_xml(root: &Path, relative: &str) {
    let path = root.join(relative);
    let output = Command::new("python3")
        .args([
            "-c",
            "import sys, xml.etree.ElementTree as ET; ET.parse(sys.argv[1])",
            path.to_str().expect("output paths are UTF-8"),
        ])
        .output()
        .unwrap_or_else(|error| panic!("python3 is required to parse XML: {error}"));
    assert!(
        output.status.success(),
        "{} is not well-formed XML: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_rust_design_contract(root: &Path) {
    assert!(root.join("blog/index.xml").exists());

    let home = read(root, "index.html");
    assert!(home.contains("data-theme-toggle"));
    assert!(home.contains("href=\"/images/favicon-32x32.png\""));
    // Navigation stays root-relative; only the canonical link is absolute.
    assert!(!home.contains("<a href=\"https://aacnsilva.com/\""));
    assert!(home.contains("<link rel=\"canonical\" href=\"https://aacnsilva.com/\" />"));

    let post = read(
        root,
        "agentic-programming-for-business-central-with-al-vs-code-and-copilot/index.html",
    );
    assert!(post.contains("class=\"post-nav\""));
    assert!(
        post.contains("href=\"/my-business-central-dev-workflow-with-glaze-wm-and-ai-agents/\"")
    );
    assert!(!post.contains("<a href=\"https://aacnsilva.com/"));

    let blog = read(root, "blog/index.html");
    assert!(blog.contains(
        "href=\"/agentic-programming-for-business-central-with-al-vs-code-and-copilot/\""
    ));
    assert!(!blog.contains("<a href=\"https://aacnsilva.com/"));
}

fn assert_unlisted_privacy_page(root: &Path) {
    let privacy = read(root, "justa/privacy/index.html");
    assert!(privacy.contains(r#"<meta name="robots" content="noindex, nofollow" />"#));
    assert!(privacy.contains("<title>Privacy Policy — Justa</title>"));
    assert!(privacy.contains("Privacy Policy — Justa"));
    assert!(privacy.contains("Política de privacidade — Justa"));
    assert!(privacy.contains("A Justa"));
    assert!(!privacy.contains("does not run a server"));
    assert!(privacy.contains("id=\"en-justina\""));
    assert!(privacy.contains("id=\"pt-justina\""));
    assert!(privacy.contains("Anthropic"));
    assert!(privacy.contains("Justa Plus"));
    assert!(privacy.contains("mailto:aacnsilva@hotmail.com"));
    assert!(privacy.contains("class=\"wordmark\""));
    assert!(privacy.contains("--bg: #F4F7FC"));
    assert!(privacy.contains("--text: #101B33"));
    assert!(privacy.contains("--cobalt: #1F4CC4"));
    assert!(privacy.contains("Start sharing"));
    assert!(privacy.contains("Join a shared household"));
    assert!(privacy.contains("Stop sharing on this iPhone"));
    assert!(privacy.contains("Começar a partilhar"));
    assert!(!privacy.contains("Create vault"));
    assert!(!privacy.contains("Open vault"));
    assert!(!privacy.contains("Joora"));
    assert!(!privacy.contains("href=\"/\""));
    assert!(!privacy.contains("href=\"/about/\""));
    assert!(!privacy.contains("href=\"/blog/\""));

    let legacy = read(root, "joora/privacy/index.html");
    assert!(legacy.contains(r#"<meta name="robots" content="noindex">"#));
    assert!(legacy.contains("/justa/privacy/"));
    assert!(legacy.contains(r#"http-equiv="refresh""#));
    assert!(legacy.contains("location.replace(\"/justa/privacy/\")"));

    let home = read(root, "index.html");
    assert!(!home.contains("/justa/privacy"));
    assert!(!home.contains("/joora/privacy"));
    assert!(!home.contains("Joora"));

    let about = read(root, "about/index.html");
    // Every page other than home carries the projects as a compact strip.
    assert!(about.contains("<div class=\"doors doors--compact\">"));
    assert!(about.contains("<a class=\"door\" href=\"/justa/\""));
    assert!(!about.contains("/justa/privacy"));
    assert!(!about.contains("/joora/privacy"));
    assert!(!about.contains("Joora"));

    let sitemap = read(root, "sitemap.xml");
    assert!(!sitemap.contains("/justa/privacy"));
    assert!(!sitemap.contains("/joora/privacy"));

    let rss = read(root, "index.xml");
    assert!(!rss.contains("/justa/privacy"));
    assert!(!rss.contains("/joora/privacy"));
    assert!(!rss.contains("Joora"));
}

fn assert_justa_fair_split_landing(root: &Path) {
    let landing = read(root, "justa/index.html");
    assert_justa_search_metadata(&landing);
    assert!(
        landing.contains("<title>Justa — Shared bills, split fairly</title>"),
        "landing should carry Justa branding"
    );
    assert!(landing.contains("appicon.png"));
    assert!(
        landing.contains("split fairly."),
        "landing should be the Fair-split page"
    );
    assert!(landing.contains("Download on the"));
    // Everything on the page is in the App Store version. Nothing is announced ahead.
    assert!(landing.contains("id=\"released\""));
    assert!(!landing.contains("Coming soon"));
    assert!(landing.contains("Justina"));
    assert!(landing.contains("id=\"max\""));
    assert!(landing.contains(r#"<div class="amount">€5,99<small>"#));
    assert!(landing.contains("€49,99 a year"));
    // Euros are the base price. The App Store converts them per country.
    assert!(landing.contains(r#"<div class="amount">€9,99<small>"#));
    assert!(landing.contains(r#"<div class="amount">€2,99<small>"#));
    assert!(landing.contains("€19,99 a year"));
    // Justa Pro lists what the app's paywall locks: scans, month chapters, savings goals.
    assert!(landing.contains("id=\"pro\""));
    assert!(landing.contains("Unlimited receipt scans"));
    assert!(landing.contains("A chapter for every month"));
    assert!(landing.contains("Savings goals with a monthly plan"));
    assert!(landing.contains("one full chapter for the household"));
    assert!(landing.contains("Objetivos de poupança"));
    assert!(!landing.contains("€7,99"));
    assert!(
        landing.contains("Prices are in euros. The App Store shows the price for your country.")
    );
    assert!(!landing.contains("Prices are for Portugal"));
    assert!(!landing.contains(r#"aria-disabled="true""#));
    assert!(landing.contains(
        r#"href="https://apps.apple.com/us/app/justa-household-management/id6813808595""#
    ));
    assert!(
        !landing.contains("noindex"),
        "the Justa landing page should be indexable"
    );
    assert!(landing.contains("href=\"./privacy/\""));
    assert!(landing.contains("href=\"./ask/\">Ask</a>"));
    assert!(landing.contains("class=\"ask-card\" href=\"./ask/\""));
    assert!(landing.contains("Questions about Justa"));
    assert!(landing.contains("Justa Plus vault"));
    assert!(landing.contains("Not for support tickets, code, or your household book."));
    assert!(!landing.contains("Ask the month"));
    assert!(landing.contains("id=\"income-a\""));
    assert!(!landing.contains("Joora"));
    assert!(!landing.contains("hero-composite"));
    assert!(!landing.contains("mockups/"));
    assert!(
        !landing.contains("screens/"),
        "landing should draw its phones in HTML, not screenshots"
    );
    assert!(!root.join("justa/screens").exists());
    assert_png(root, "justa/wordmark.png");
    assert_png(root, "justa/appicon.png");
    for (theme, paper, action) in [
        ("azulejo", "#EEF3FB", "#1D46B8"),
        ("jacaranda", "#F6F1FC", "#5A2DB5"),
        ("algarve", "#FBF3E6", "#036664"),
        ("tejo", "#0C1221", "#86A8FF"),
        ("ginja", "#190E14", "#FF85BA"),
        ("fado", "#15100C", "#F4C95E"),
    ] {
        let palette = format!("[data-theme=\"{theme}\"] {{ --paper: {paper};");
        assert!(
            landing.contains(&palette),
            "{theme} should match the app palette"
        );
        assert!(
            landing.contains(&format!("--fill: {action};")),
            "{theme} action colour"
        );
        assert!(
            landing.contains(&format!("data-pick=\"{theme}\"")),
            "{theme} should be pickable"
        );
    }
    // The hero is the split itself: sliders, then a Settle up button that lands on "All square".
    assert!(landing.contains("data-demo=\"settle-up\""));
    assert!(landing.contains("id=\"calc-square\""));
    // Privacy says where everything goes, including what does leave the iPhone.
    assert!(landing.contains("id=\"privacy\""));
    // Justina sends questions to a service, so neither claim is true any more.
    assert!(!landing.contains("Data Not Collected"));
    assert!(!landing.contains("no server"));
    assert!(landing.contains("Questions to Justina"));
    assert!(landing.contains("Where everything goes"));
    assert!(landing.contains("Anyone who can open that folder can read the book"));
    // Plans say exactly where free stops.
    assert!(landing.contains("id=\"plans\""));
    assert!(landing.contains("Exactly where free stops"));
    // Both languages share one grid cell, so switching language shifts nothing.
    assert!(landing.contains(".en, .pt { grid-area: 1 / 1;"));
    assert!(landing.contains("Read on this iPhone. Nothing is uploaded."));
    assert!(landing.contains("Justa on both iPhones"));
    assert!(landing.contains("data-set-lang=\"pt\""));
    assert!(landing.contains("justa-lang"));
    assert!(landing.contains("lang=\"pt-PT\""));
    assert!(landing.contains("O dinheiro da casa"));
    assert!(landing.contains("sem o aperto"));
    assert!(landing.contains("Contas partilhadas"));
    assert!(landing.contains("Descarregar na"));
    assert!(!landing.contains("Em breve"));
    assert!(landing.contains("pasta do cofre da Justa Plus"));
    assert!(landing.contains("política de privacidade"));
    assert!(landing.contains("Começar a partilhar"));
    assert!(landing.contains("Entrar numa casa partilhada"));
    assert!(!landing.contains("você"));
    assert!(!landing.contains("arquivo"));
    assert_justa_footer(&landing);

    let privacy = read(root, "justa/privacy/index.html");
    assert!(privacy.contains("Privacy Policy — Justa"));
    assert!(privacy.contains("Política de privacidade — Justa"));
    assert!(privacy.contains("A Justa"));
    assert!(privacy.contains("wordmark.png"));
    assert!(privacy.contains("alt=\"justa\""));
    assert!(!privacy.contains("Coming soon"));
    assert!(!privacy.contains("Em breve"));
    assert!(!privacy.contains("btn-coming"));
    assert!(!privacy.contains("split fairly"));
    assert_justa_footer(&privacy);
    assert!(privacy.contains("href=\"../ask/\">Ask</a>"));

    // Ask Justa opens from a launcher in the corner of every Justa page.
    assert!(landing.contains(r#"<script src="ask-widget.js" defer></script>"#));
    assert!(privacy.contains(r#"<script src="../ask-widget.js" defer></script>"#));
    let widget = read(root, "justa/ask-widget.js");
    // It asks the agent runtime's "justa-ask" tenant, not the old justa-ask worker.
    assert!(widget.contains(
        r#"const ENDPOINT = "https://agent-runtime.aacnsilva.workers.dev/v1/tenants/justa-ask";"#
    ));
    assert!(widget.contains("fetch(`${ENDPOINT}/runs`"));
    assert!(widget.contains("fetch(`${ENDPOINT}/status`)"));
    assert!(!widget.contains("justa-ask.aacnsilva.workers.dev"));
    assert!(widget.contains("is answered from Justa’s public notes"));
    assert!(widget.contains("é respondida a partir das notas públicas da Justa"));
    assert!(!widget.contains("Haiku"));
    assert!(!widget.contains("Anthropic"));
    assert!(widget.contains("pasta do cofre da Justa Plus"));
    // The panel can be widened to the whole window, in both languages.
    assert!(widget.contains(r#"class="ja-full""#));
    assert!(widget.contains("Exit full screen"));
    assert!(widget.contains("Sair do ecrã inteiro"));
    assert!(widget.contains(r#"launcher.className = "ja-launcher";"#));
    // The answer streams in as it is written. Limits and errors still answer in JSON.
    assert!(widget.contains(r#"accept: "text/event-stream""#));
    assert!(widget.contains("response.json()"));
    assert!(!widget.contains("sk-ant-"));

    // The old address still works: it opens the panel over the landing page.
    let ask = read(root, "justa/ask/index.html");
    assert!(ask.contains(r#"<meta name="robots" content="noindex, nofollow" />"#));
    assert!(ask.contains("<title>Ask — Justa</title>"));
    assert!(ask.contains(r#"location.replace("../?ask" + location.hash);"#));
    assert!(ask.contains("Perguntas sobre a Justa"));
    assert!(!ask.contains("sk-ant-"));

    let sitemap = read(root, "sitemap.xml");
    assert!(
        sitemap.contains("<loc>https://aacnsilva.com/justa/</loc>"),
        "the Justa landing page belongs in the sitemap"
    );
    assert!(!sitemap.contains("https://aacnsilva.com/justa/ask/"));
    assert!(!sitemap.contains("https://aacnsilva.com/justa/privacy/"));
    assert!(!sitemap.contains("https://aacnsilva.com/joora/"));
}

/// Head-only search metadata: one official URL, and a parseable app description.
fn assert_justa_search_metadata(landing: &str) {
    let head_end = landing
        .find("</head>")
        .expect("Justa landing head should close");
    let canonical = r#"<link rel="canonical" href="https://aacnsilva.com/justa/" />"#;
    let canonical_at = landing
        .find(canonical)
        .expect("Justa landing should declare its canonical URL");
    assert!(canonical_at < head_end, "canonical link belongs in <head>");
    assert_eq!(landing.matches(canonical).count(), 1);

    let marker = r#"<script type="application/ld+json">"#;
    let json_at = landing
        .find(marker)
        .expect("Justa landing should describe the app in JSON-LD");
    assert!(json_at < head_end, "JSON-LD belongs in <head>");
    assert_eq!(landing.matches(marker).count(), 1);
    let json = landing[json_at + marker.len()..]
        .split_once("</script>")
        .map(|(body, _)| body.trim())
        .expect("JSON-LD script should close");
    assert_mobile_application_json_ld(json);
}

fn assert_mobile_application_json_ld(json: &str) {
    let output = Command::new("python3")
        .args(["-c", MOBILE_APPLICATION_JSON_LD_CHECK, json])
        .output()
        .unwrap_or_else(|error| panic!("python3 is required to parse JSON: {error}"));
    assert!(
        output.status.success(),
        "Justa JSON-LD is not a valid MobileApplication: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const MOBILE_APPLICATION_JSON_LD_CHECK: &str = r#"
import json, sys

data = json.loads(sys.argv[1])
if not isinstance(data, dict):
    raise SystemExit("JSON-LD must be one object")

expected = {
    "@context": "https://schema.org",
    "@type": "MobileApplication",
    "name": "Justa",
    "operatingSystem": "iOS",
    "applicationCategory": "FinanceApplication",
    "description": "Shared bills, split fairly. Justa plans the month, splits it by income, logs the extras, and tells you who pays whom. Private by design: no account, no ads, no analytics, and your book stays on your iPhone.",
    "url": "https://aacnsilva.com/justa/",
    "installUrl": "https://apps.apple.com/app/id6813808595",
    "sameAs": "https://apps.apple.com/app/id6813808595",
    "image": "https://aacnsilva.com/justa/og-image.png",
}
for key, value in expected.items():
    if data.get(key) != value:
        raise SystemExit(f"{key}: expected {value!r}, got {data.get(key)!r}")

for role in ("author", "publisher"):
    person = data.get(role)
    if (
        not isinstance(person, dict)
        or person.get("@type") != "Person"
        or person.get("name") != "António Silva"
        or person.get("url") != "https://aacnsilva.com"
    ):
        raise SystemExit(f"{role} is {person!r}")

offers = data.get("offers")
if (
    not isinstance(offers, dict)
    or offers.get("@type") != "Offer"
    or offers.get("price") != "0"
    or offers.get("priceCurrency") != "EUR"
):
    raise SystemExit(f"offers is {offers!r}")

banned = {"aggregateRating", "review", "reviewRating", "ratingValue", "ratingCount"}

def walk(node):
    if isinstance(node, dict):
        found = banned.intersection(node)
        if found:
            raise SystemExit("unexpected rating or review data: " + ", ".join(sorted(found)))
        for child in node.values():
            walk(child)
    elif isinstance(node, list):
        for child in node:
            walk(child)

walk(data)
"#;

fn assert_justa_footer(page: &str) {
    assert!(page.contains("Made with care in Porto · © Justa"));
    assert!(page.contains("Feito com cuidado no Porto · © Justa"));
    assert!(!page.contains("Made with care in Lisbon"));
    assert!(!page.contains("Feito com cuidado em Lisboa"));
}

fn assert_png(root: &Path, relative: &str) {
    let path = root.join(relative);
    let bytes = fs::read(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    assert!(
        bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "{relative} should be a PNG"
    );
}

fn read(root: &Path, relative: &str) -> String {
    fs::read_to_string(root.join(relative))
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", root.join(relative).display()))
}

fn run(program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .status()
        .unwrap_or_else(|error| panic!("failed to run {program}: {error}"));
    assert!(status.success(), "{program} should exit successfully");
}

fn target_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("stale test output is removable");
    }
    dir
}
