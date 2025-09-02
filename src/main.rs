//! This program fetches the current rustls releases from the
//! github API, and then writes markdown pages for each one
//! into the specified output directory.

use clap::Parser;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let client = octocrab::instance();

    for release in client
        .repos(&args.user, &args.repo)
        .releases()
        .list()
        .per_page(255)
        .send()
        .await?
    {
        let (false, Some(title), Some(body), Some(time)) = (
            release.draft,
            release.name,
            release.body,
            release.published_at,
        ) else {
            continue;
        };

        let title = title.replace("v/", "");
        let long_title = match title.contains(&args.repo) {
            true => title.clone(),
            false => format!("{} {title}", args.repo),
        };

        let date = time.format("%Y-%m-%d").to_string();
        let mut filename = date.clone();
        filename.push_str("-release-");
        filename.push_str(&title.replace(" ", "-").replace("/", "-"));
        filename.push_str(".md");

        let mut content = format!(
            "+++\n\
title = \"{long_title} release\"\n\
date = {date}\n\
\n\
[taxonomies]\n\
tags = [\"release\"]\n\
+++\n\
\n"
        );
        content.push_str(&markdown_raw_links(&github_user_names(&github_issues(
            &args, &body,
        ))));
        content.push_str(&format!("\n\n**Github Release**: <{}>\n", release.html_url));

        std::fs::write(format!("{}/{filename}", args.output_dir), content).unwrap();
        println!("wrote {filename}");
    }

    Ok(())
}

fn github_user_names(body: &str) -> String {
    regex::Regex::new(r"(\s)@([A-Za-z0-9-]+)")
        .unwrap()
        .replace_all(body, "$1[@$2](https://github.com/$2)")
        .to_string()
}

fn github_issues(args: &Args, body: &str) -> String {
    regex::Regex::new(r"(\s)#([0-9]+)")
        .unwrap()
        .replace_all(
            body,
            &format!(
                "$1[#$2](https://github.com/{}/{}/issues/$2)",
                args.user, args.repo
            ),
        )
        .to_string()
}

fn markdown_raw_links(body: &str) -> String {
    regex::Regex::new(r"([^<(])(https://[^\s]+)")
        .unwrap()
        .replace_all(body, "$1<$2>")
        .to_string()
}

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, help = "Github user/organization")]
    user: String,

    #[arg(long, help = "Github repo")]
    repo: String,

    #[arg(long, help = "Output directory. Must exist.")]
    output_dir: String,
}
