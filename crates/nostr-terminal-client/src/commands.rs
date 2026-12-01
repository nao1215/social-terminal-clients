//! Command surface; protocol operations are shared with the full-screen client.
use crate::{
    accounts,
    api::{Client, actions, event::Unsigned, media, relay::Filter},
    config::Config,
    error::{Error, Result},
    output,
};
use clap::{Args, Subcommand};
use serde_json::{Value, json};
use std::{
    io::{self, Read, Write},
    num::NonZeroUsize,
    path::PathBuf,
};
use terminal_kit::cli::{DownloadArgs, LimitArgs};

#[derive(Args, Default)]
pub(crate) struct ReadRelays {
    /// Override relays (repeat for 1 to 16 URLs): wss://, or ws:// on localhost. Without an account: wss://relay.damus.io and wss://nos.lol, and wss://search.nos.today for text search.
    #[arg(long = "relay", value_name = "URL")]
    relays: Vec<String>,
}

impl Command {
    /// Move the effective override into the run context after root/child merging.
    pub(crate) fn take_read_relays(&mut self) -> Vec<String> {
        match self {
            Self::Author { read_relays, .. }
            | Self::Note { read_relays, .. }
            | Self::Thread { read_relays, .. }
            | Self::Search { read_relays, .. }
            | Self::Download { read_relays, .. } => std::mem::take(&mut read_relays.relays),
            _ => Vec::new(),
        }
    }

    /// Merge relay overrides before loading any account or opening a connection.
    pub(crate) fn with_relays(mut self, mut relays: Vec<String>) -> Result<Self> {
        if relays.is_empty() {
            return Ok(self);
        }
        match &mut self {
            Self::Author { read_relays, .. }
            | Self::Note { read_relays, .. }
            | Self::Thread { read_relays, .. }
            | Self::Search { read_relays, .. }
            | Self::Download { read_relays, .. } => {
                relays.append(&mut read_relays.relays);
                read_relays.relays = relays;
            }
            _ => {
                return Err(Error::usage(crate::login::localized(terminal_kit::n!(
                    "--relay cannot be used with this command; put login relays after login"
                ))));
            }
        }
        Ok(self)
    }
}

#[derive(Args, Default)]
pub(crate) struct ReadFilter {
    /// Omit posts by this npub or hex key (repeatable); keep reading to --limit.
    #[arg(long)]
    exclude_author: Vec<String>,
}

#[derive(Args, Default)]
pub(crate) struct Continuation {
    /// Resume with the next token (until timestamp); --before also accepts an exclusive RFC 3339 time.
    #[arg(long, visible_alias = "before", value_name = "TOKEN", value_parser = parse_cursor)]
    cursor: Option<Cursor>,
}

#[derive(Clone, Debug)]
struct Cursor {
    until: u64,
    seen: Vec<String>,
}

/// Notes, or with --accounts the accounts whose profile matches the text,
/// printed as `profile` prints them.
fn search(client: &Client, command: Command, json: bool) -> Result<(Vec<Value>, Vec<String>)> {
    let Command::Search {
        text,
        accounts,
        count,
        continuation,
        read_filter,
        ..
    } = command
    else {
        unreachable!("only search is passed here")
    };
    if !accounts {
        return continued_posts(
            client,
            count.limit.get(),
            &continuation,
            &read_filter,
            false,
            |n, until| client.search_page(&text, n, until),
        );
    }
    let out = client.search_accounts(&text, count.limit.get())?;
    let values = out
        .value
        .iter()
        .map(|e| {
            let mut value = output::account(&e.pubkey, Some(e))?;
            // A list reads best with one line of each about; --json keeps it whole.
            if !json && let Some(about) = value["description"].as_str() {
                value["description"] = json!(about.lines().next().unwrap_or(""));
            }
            Ok(value)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((values, out.warnings))
}

fn parse_cursor(value: &str) -> std::result::Result<Cursor, String> {
    if let Ok(time) = value.parse::<jiff::Timestamp>() {
        return u64::try_from(time.as_second() - 1)
            .map(|until| Cursor {
                until,
                seen: vec![],
            })
            .map_err(|_invalid| "--before must be after the Unix epoch".into());
    }
    let (time, ids) = value.split_once(':').unwrap_or((value, ""));
    let until = time.parse::<u64>().map_err(|_invalid| {
        "expected an until timestamp, next cursor token, or RFC 3339 datetime".to_string()
    })?;
    let seen: Vec<_> = ids
        .split(',')
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect();
    if seen
        .iter()
        .any(|id| crate::api::event::bytes::<32>(id).is_err())
    {
        return Err("invalid event ID in cursor".into());
    }
    Ok(Cursor { until, seen })
}

#[derive(Args)]
pub(crate) struct Post {
    /// Public text; - reads standard input.
    text: String,
    /// Reply to this event ID, note or nevent.
    #[arg(long)]
    reply: Option<String>,
    /// Quote this event using NIP-18 q tags.
    #[arg(long)]
    quote: Option<String>,
    /// Content warning; readers initially hide the content.
    #[arg(long)]
    cw: Option<String>,
    /// Image to upload through configured Blossom servers (repeatable).
    #[arg(long)]
    image: Vec<PathBuf>,
    /// Video to upload through Blossom.
    #[arg(long)]
    video: Option<PathBuf>,
    /// Alt text for attachments, in order.
    #[arg(long)]
    alt: Vec<String>,
    /// Show the plan without contacting relays, signing or uploading.
    #[arg(long)]
    dry_run: bool,
}
#[derive(Subcommand)]
pub(crate) enum Command {
    /// Read your profile.
    Whoami,
    /// Read your own and followed authors' notes.
    #[command(alias = "tl")]
    Timeline {
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
        #[command(flatten)]
        continuation: Continuation,
        #[command(flatten)]
        read_filter: ReadFilter,
    },
    /// Read mentions, replies, quotes, reactions and reposts.
    #[command(alias = "notif")]
    Notifications {
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
        /// Mark the returned notifications as read locally for this account.
        #[arg(long)]
        seen: bool,
    },
    /// Read profile metadata by public key, npub or nprofile.
    Profile { actor: Option<String> },
    /// Read an author's notes and reposts.
    Author {
        actor: String,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
        #[command(flatten)]
        continuation: Continuation,
        #[command(flatten)]
        read_relays: ReadRelays,
    },
    /// Read one event by ID, note or nevent.
    Note {
        id: String,
        #[command(flatten)]
        read_relays: ReadRelays,
    },
    /// Read a note's ancestors and replies (at most 32 ancestors).
    #[command(mut_arg("limit", |arg| arg.help(crate::login::localized(terminal_kit::n!("Maximum replies (at least one); ancestors and the requested post do not count.")))))]
    Thread {
        id: String,
        #[command(flatten)]
        limit: LimitArgs<NonZeroUsize>,
        #[command(flatten)]
        read_relays: ReadRelays,
    },
    /// Search #hashtags, or text on relays advertising NIP-50.
    Search {
        text: String,
        /// Search profiles (kind 0) on the NIP-50 relays instead of notes; newest first, one per key.
        #[arg(long, conflicts_with_all = ["cursor", "exclude_author"])]
        accounts: bool,
        #[command(flatten)]
        continuation: Continuation,
        #[command(flatten)]
        read_filter: ReadFilter,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
        #[command(flatten)]
        read_relays: ReadRelays,
    },
    /// Publish a public note.
    Post(Post),
    /// Publish a reaction (NIP-25).
    Like {
        id: String,
        #[arg(long, default_value = "+")]
        reaction: String,
    },
    /// Request deletion of your reactions to a note.
    Unlike { id: String },
    /// Repost a note.
    Repost { id: String },
    /// Request deletion of your reposts of a note.
    Unrepost { id: String },
    /// Request deletion of your own event; relays decide whether to honor it.
    Delete {
        id: String,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// List observed reactions to a note.
    Likes {
        id: String,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
    },
    /// List observed reposts of a note.
    Reposts {
        id: String,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
    },
    /// Add an author to your kind-3 list.
    Follow { actor: String },
    /// Remove an author from your kind-3 list.
    Unfollow { actor: String },
    /// Read an author's public follow list.
    Follows { actor: Option<String> },
    /// Read observed followers; this is not a network-wide count.
    Followers {
        actor: Option<String>,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
    },
    /// Add an author to the public NIP-51 mute list; block has the same meaning.
    #[command(alias = "block")]
    Mute { actor: String },
    /// Remove an author from the public mute list.
    #[command(alias = "unblock")]
    Unmute { actor: String },
    /// Read your public mute list.
    #[command(alias = "blocks")]
    Mutes,
    /// Publish a public NIP-56 report; relays decide what to honor.
    Report {
        id: String,
        #[arg(long, default_value = "other")]
        reason: String,
        #[arg(long, default_value = "")]
        comment: String,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Merge a JSON object into your kind-0 profile, retaining unknown fields.
    ProfileUpdate { patch: String },
    /// Upload an attachment with metadata removed, returning NIP-92 fields.
    Upload {
        path: PathBuf,
        #[arg(long, default_value = "")]
        alt: String,
    },
    /// Save a note's attachments (never overwrite an existing file).
    ///
    /// A link to a picture or a video is saved as author-id-link1.ext; other
    /// links are listed in --json and --info.
    #[command(mut_arg("output", |arg| arg.value_name("OUTPUT").help("Folder to save files in (default: platform Downloads/nstr)")))]
    Download {
        id: String,
        #[command(flatten)]
        files: DownloadArgs,
        #[command(flatten)]
        read_relays: ReadRelays,
    },
    /// List saved configurations or choose the default account.
    Accounts {
        #[arg(long = "use")]
        select: Option<String>,
    },
    /// Save an account configuration; key material remains in your key file.
    #[command(
        long_about = crate::login::localized(terminal_kit::n!("Save an account configuration, prompting for missing values in a terminal.\nThe key stays in your file; nstr reads it only to sign and decrypt (and validates it at login).\nSave one nsec or 64-hex secret key in the file; login makes it private on Unix.\nUse a NIP-46 bunker URI instead of a key file for remote signing.\nConfigure 1 to 16 relays. Never paste a secret key into a prompt or flag."))
    )]
    Login {
        #[arg(help = crate::login::localized(terminal_kit::n!("Account name (prompt default: main).")))]
        name: Option<String>,
        #[arg(help = crate::login::localized(terminal_kit::n!("Public key as hex, npub or nprofile; derived when a key file is given.")))]
        #[arg(long)]
        public_key: Option<String>,
        #[arg(help = crate::login::localized(terminal_kit::n!("Path to your secret-key file (nsec or 64-hex).")))]
        #[arg(long, conflicts_with = "bunker")]
        key_file: Option<PathBuf>,
        #[arg(help = crate::login::localized(terminal_kit::n!("NIP-46 bunker URI to use instead of a key file.")))]
        #[arg(long)]
        bunker: Option<String>,
        #[arg(help = crate::login::localized(terminal_kit::n!("Relay URL (ws:// or wss://); repeat or comma-separate for 1 to 16 relays.")))]
        #[arg(long, value_delimiter = ',')]
        relay: Vec<String>,
    },
    /// Remove a saved configuration (does not delete the key file).
    Logout {
        name: String,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Read or send NIP-17 private messages using kind-10050 DM relays.
    Chat {
        actor: Option<String>,
        text: Option<String>,
        #[command(flatten)]
        count: LimitArgs<NonZeroUsize>,
    },
    /// Publish configured dmRelays as your kind-10050 inbox list.
    DmRelays,
}
fn input(text: String) -> Result<String> {
    if text != "-" {
        return Ok(text);
    }
    let mut out = String::new();
    io::stdin()
        .take(65536)
        .read_to_string(&mut out)
        .map_err(Error::file)?;
    if out.len() >= 65536 {
        return Err(Error::usage("stdin exceeds 65535 bytes"));
    }
    Ok(out)
}
fn confirm(yes: bool, action: &str) -> Result<bool> {
    if yes {
        return Ok(true);
    }
    eprint!("{action}? [y/N] ");
    io::stderr().flush().map_err(Error::file)?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).map_err(Error::file)?;
    Ok(answer.trim().eq_ignore_ascii_case("y"))
}
fn wrote(
    client: &Client<'_>,
    draft: Unsigned,
    action: &str,
    target: Option<&str>,
) -> Result<(Vec<Value>, Vec<String>)> {
    let out = client.publish(draft)?;
    let mut value = output::publication(&out.value, out.answered)?;
    value["action"] = json!(action);
    value["target"] = json!(target);
    Ok((vec![value], out.warnings))
}
pub(crate) fn run(
    command: Command,
    ctx: &crate::execution::ExecutionContext,
) -> Result<(Vec<Value>, Vec<String>)> {
    let account = ctx.account.as_deref();
    match &command {
        Command::Accounts { select } => {
            if accounts::list()?.is_empty() {
                Config::load_account(account)?;
            }
            if let Some(s) = select {
                accounts::select(s)?;
            }
            let current = accounts::current()?;
            return Ok((
                accounts::list()?
                    .into_iter()
                    .map(|s| {
                        let config = Config::load_account(Some(&s))?;
                        let mut value = output::user(&config.public)?;
                        value["current"] = json!(current.as_deref() == Some(s.as_str()));
                        value["name"] = json!(s);
                        value["service"] = json!("nostr");
                        Ok(value)
                    })
                    .collect::<Result<_>>()?,
                vec![],
            ));
        }
        Command::Login {
            name,
            public_key,
            key_file,
            bunker,
            relay,
        } => {
            let mut login = crate::login::Details {
                name: name.clone(),
                public: public_key.clone(),
                key_file: key_file.clone(),
                bunker: bunker.clone(),
                relays: relay.clone(),
                search_relays: Vec::new(),
                lang: ctx.lang,
                repaired: None,
            };
            use std::io::IsTerminal;
            let interactive = io::stdin().is_terminal();
            let result = login
                .complete(
                    &mut io::stdin().lock(),
                    &mut io::stderr().lock(),
                    interactive,
                )
                .and_then(|()| login.validate());
            let (name, data) = result.map_err(|mut error| {
                error.error = crate::i18n::CATALOG.t(login.lang, &error.error).into();
                error
            })?;
            let public = data["publicKey"].as_str().unwrap_or_default();
            accounts::add(Some(&name), data.clone())?;
            // The first saved account, or one replacing a missing current
            // account, becomes current so that plain `nstr` commands use it.
            let first = Config::load_account(None).is_err();
            if interactive || first {
                accounts::select(&name)?;
            }
            if interactive {
                crate::login::saved(&mut io::stderr().lock(), login.lang, &name)?;
            }
            return Ok((
                vec![
                    json!({"id":public,"username":output::user(public)?["username"],"host":null,"service":"nostr","name":name}),
                ],
                vec![],
            ));
        }

        Command::Logout { name, yes } => {
            if confirm(*yes, "Remove saved account")? {
                accounts::remove(name)?;
            }
            return Ok((vec![], vec![]));
        }
        _ => (),
    }
    // A dry run needs neither an account nor a signer and performs no networking.
    if let Command::Post(p) = &command
        && p.dry_run
    {
        let text = input(p.text.clone())?;
        validate_post(p, &text)?;
        let mut preview = json!({"action":"post","dryRun":true,"text":text,"replyId":p.reply,"quoteId":p.quote,"cw":p.cw,"files":p.image.iter().chain(p.video.iter()).map(|p|p.display().to_string()).collect::<Vec<_>>(),"alt":p.alt});
        // Loading config only parses local settings; it never opens the key file
        // or creates a client. Missing or invalid config must not prevent a preview.
        if let Ok(config) = Config::load_account(account) {
            preview["relays"] = json!(config.relays);
            preview["user"] = output::user(&config.public)?;
        }
        return Ok((vec![preview], vec![]));
    }
    if let Command::Post(p) = &command
        && p.text != "-"
    {
        validate_post(p, &p.text)?;
    }
    let config = match &command {
        Command::Author { .. }
        | Command::Note { .. }
        | Command::Thread { .. }
        | Command::Search { .. }
        | Command::Download { .. } => Config::load_read(account, &ctx.relays)?,
        _ => Config::load_account(account)?,
    };
    let client = Client::new(&config);
    match command {
        Command::Whoami | Command::Profile { actor: None } => {
            let out = client.profile(&config.public)?;
            Ok((
                vec![output::account(&config.public, out.value.as_ref())?],
                out.warnings,
            ))
        }
        Command::Profile { actor: Some(actor) } => {
            let actor = actions::public(&actor)?;
            let out = client.profile(&actor)?;
            Ok((
                vec![output::account(&actor, out.value.as_ref())?],
                out.warnings,
            ))
        }
        Command::Timeline {
            count,
            continuation,
            read_filter,
        } => {
            let home = client.home_filter()?;
            let mut result = continued_posts(
                &client,
                count.limit.get(),
                &continuation,
                &read_filter,
                true,
                |n, until| {
                    let mut filter = home.value.clone();
                    filter.until = until;
                    client.relays().query(filter, n)
                },
            )?;
            result.1.extend(home.warnings);
            Ok(result)
        }
        Command::Notifications { count, seen } => {
            let out = client.notifications(count.limit.get())?;
            let mut state = crate::read_state::ReadState::load(&config.public)?;
            if seen {
                state.seen.extend(out.value.iter().map(|e| e.id.clone()));
                state.save(&config.public)?;
            }
            let mut values = out
                .value
                .iter()
                .map(|e| {
                    let mut v = output::notification(e)?;
                    v["isRead"] = json!(state.seen.contains(&e.id));
                    Ok(v)
                })
                .collect::<Result<Vec<_>>>()?;
            let mut warnings = out.warnings;
            client.enrich(&mut values, &mut warnings);
            Ok((values, warnings))
        }
        Command::Author {
            actor,
            count,
            continuation,
            ..
        } => {
            let author = actions::public(&actor)?;
            continued_posts(
                &client,
                count.limit.get(),
                &continuation,
                &ReadFilter::default(),
                false,
                |n, until| {
                    client.relays().query(
                        Filter {
                            kinds: vec![1, 6, 16],
                            authors: vec![author.clone()],
                            until,
                            ..Filter::default()
                        },
                        n,
                    )
                },
            )
        }
        Command::Note { id, .. } => {
            let out = client.note(&id)?;
            client.posts(crate::api::relay::Outcome {
                value: vec![out.value],
                warnings: out.warnings,
                answered: out.answered,
            })
        }
        Command::Thread {
            id,
            limit: LimitArgs { limit },
            ..
        } => client.posts(client.thread(&id, limit.get())?),
        found @ Command::Search { .. } => search(&client, found, ctx.json),
        Command::Post(p) => {
            let text = input(p.text.clone())?;
            validate_post(&p, &text)?;
            let reply = p
                .reply
                .as_ref()
                .map(|id| client.note(id).map(|o| o.value))
                .transpose()?;
            let quote = p
                .quote
                .as_ref()
                .map(|id| client.note(id).map(|o| o.value))
                .transpose()?;
            let mut draft = actions::post(
                text,
                reply.as_ref(),
                quote.as_ref(),
                p.cw.as_deref(),
                &config.relays[0],
            );
            for (i, path) in p.image.iter().chain(p.video.iter()).enumerate() {
                let tag = client.upload(path, p.alt.get(i).map_or("", String::as_str))?;
                draft.content.push('\n');
                draft.content.push_str(tag[1].trim_start_matches("url "));
                draft.tags.push(tag);
            }
            wrote(&client, draft, "post", None)
        }
        Command::Like { id, reaction } => {
            let note = client.note(&id)?.value;
            wrote(
                &client,
                actions::reaction(&note, &reaction),
                "like",
                Some(&note.id),
            )
        }
        Command::Repost { id } => {
            let note = client.note(&id)?.value;
            wrote(
                &client,
                actions::repost(&note, &config.relays[0])?,
                "repost",
                Some(&note.id),
            )
        }
        Command::Unlike { ref id } | Command::Unrepost { ref id } => {
            let kind = if matches!(command, Command::Unlike { .. }) {
                7
            } else {
                6
            };
            let action = if kind == 7 { "unlike" } else { "unrepost" };
            let note = client.note(id)?.value;
            match client.retract(&note, kind)? {
                Some(d) => wrote(&client, d, action, Some(&note.id)),
                None => Ok((
                    vec![
                        json!({"action":action,"target":note.id,"id":null,"url":null,"already":true}),
                    ],
                    vec![],
                )),
            }
        }
        Command::Delete { id, yes } => {
            if !confirm(yes, "Publish deletion request")? {
                return Ok((vec![], vec![]));
            }
            let note = client.note(&id)?.value;
            wrote(
                &client,
                actions::deletion(&[note], &config.public, "")?,
                "delete",
                Some(&id),
            )
        }
        Command::Likes { ref id, ref count } | Command::Reposts { ref id, ref count } => {
            let kind = if matches!(command, Command::Likes { .. }) {
                7
            } else {
                6
            };
            client.posts(client.relays().query(
                Filter {
                    kinds: vec![kind],
                    references: vec![actions::id(id)?],
                    ..Filter::default()
                },
                count.limit.get(),
            )?)
        }
        Command::Follow { ref actor }
        | Command::Unfollow { ref actor }
        | Command::Mute { ref actor }
        | Command::Unmute { ref actor } => {
            let (kind, add, action) = match command {
                Command::Follow { .. } => (3, true, "follow"),
                Command::Unfollow { .. } => (3, false, "unfollow"),
                Command::Mute { .. } => (10000, true, "mute"),
                _ => (10000, false, "unmute"),
            };
            wrote(
                &client,
                client.relation(kind, actor, add)?,
                action,
                Some(actor),
            )
        }
        Command::Follows { .. } | Command::Mutes => {
            let (kind, who) = match &command {
                Command::Follows { actor } => (3, actor.as_deref().unwrap_or(&config.public)),
                _ => (10000, config.public.as_str()),
            };
            let out = client.latest_for(kind, who)?;
            let mut values = Vec::new();
            if let Some(e) = out.value {
                for p in e.tag_values("p") {
                    if crate::api::event::bytes::<32>(p).is_ok() {
                        values.push(output::user(p)?);
                    }
                }
            }
            Ok((values, out.warnings))
        }
        Command::Followers { actor, count } => {
            let out = client.relays().query(
                Filter {
                    kinds: vec![3],
                    mentions: vec![actions::public(actor.as_deref().unwrap_or(&config.public))?],
                    ..Filter::default()
                },
                count.limit.get(),
            )?;
            Ok((
                out.value
                    .iter()
                    .map(|e| output::user(&e.pubkey))
                    .collect::<Result<_>>()?,
                out.warnings,
            ))
        }
        Command::Report {
            id,
            reason,
            comment,
            yes,
        } => {
            if !confirm(yes, "Publish public report")? {
                return Ok((vec![], vec![]));
            }
            let note = client.note(&id)?.value;
            wrote(
                &client,
                actions::report(&note, &reason, &comment)?,
                "report",
                Some(&id),
            )
        }
        Command::ProfileUpdate { patch } => wrote(
            &client,
            client.update_profile(serde_json::from_str(&input(patch)?).map_err(Error::usage)?)?,
            "profile-update",
            None,
        ),
        Command::Upload { path, alt } => {
            Ok((vec![json!({"imeta":client.upload(&path,&alt)?})], vec![]))
        }
        Command::Download { id, files, .. } => download(&client, &id, files),

        Command::Chat { actor, text, count } => client.chat(
            actor.as_deref(),
            text.map(input).transpose()?.as_deref(),
            count.limit.get(),
        ),
        Command::DmRelays => wrote(&client, client.inbox_list()?, "dm-relays", None),
        Command::Accounts { .. } | Command::Login { .. } | Command::Logout { .. } => {
            Err(Error::usage("account command was not handled"))
        }
    }
}
fn download(client: &Client, id: &str, files: DownloadArgs) -> Result<(Vec<Value>, Vec<String>)> {
    let note = client.note(id)?.value;
    let dir = media::download_dir(files.directory.output)?;
    Ok((media::save_note(&note, &dir, files.info)?, vec![]))
}

fn validate_post(p: &Post, text: &str) -> Result<()> {
    if text.trim().is_empty() && p.image.is_empty() && p.video.is_none() {
        return Err(Error::usage("post text must not be empty"));
    }
    if p.alt.len() > p.image.len() + usize::from(p.video.is_some()) {
        return Err(Error::usage("more alt texts than attachments"));
    }
    Ok(())
}

fn continued_posts(
    client: &Client,
    limit: usize,
    continuation: &Continuation,
    read: &ReadFilter,
    apply_mutes: bool,
    fetch: impl Fn(
        usize,
        Option<u64>,
    ) -> Result<crate::api::relay::Outcome<Vec<crate::api::event::Event>>>,
) -> Result<(Vec<Value>, Vec<String>)> {
    let excluded = read
        .exclude_author
        .iter()
        .map(|a| actions::public(a))
        .collect::<Result<Vec<_>>>()?;
    let start = continuation.cursor.as_ref();
    // Ask for exactly the page: one more event would keep the relay reader
    // from stopping at the count it wanted and wait for the end of the
    // stored events, which doubled the time of a 100-post read. A full page
    // therefore prints a next token, which may lead to an empty page. The
    // token is the last printed second and the printed IDs of that second:
    // `until` includes that second, and the IDs keep its printed events out.
    let mut wanted = limit;
    loop {
        let mut result = fetch(wanted, start.map(|c| c.until))?;
        let exhausted = result.value.len() < wanted;
        if apply_mutes {
            result = client.visible(result);
        }
        result.value.retain(|e| {
            !excluded.contains(&e.pubkey) && !start.is_some_and(|c| c.seen.contains(&e.id))
        });
        if result.value.len() >= limit || exhausted {
            result.value.truncate(limit);
            let next = match result.value.last() {
                Some(last) if !exhausted => {
                    let mut ids = start
                        .filter(|c| c.until == last.created_at)
                        .map(|c| c.seen.clone())
                        .unwrap_or_default();
                    ids.extend(
                        result
                            .value
                            .iter()
                            .filter(|e| e.created_at == last.created_at)
                            .map(|e| e.id.clone()),
                    );
                    Some(format!("{}:{}", last.created_at, ids.join(",")))
                }
                _ => None,
            };
            let posts = client.posts(result)?;
            if let Some(next) = next {
                terminal_kit::output::write_next_cursor(&mut io::stderr().lock(), &next)
                    .map_err(|e| Error::file(e.to_string()))?;
            }
            return Ok(posts);
        }
        wanted = wanted
            .checked_mul(2)
            .ok_or_else(|| Error::network("too many excluded events to continue"))?;
    }
}

#[cfg(test)]
mod continuation_tests {
    #[test]
    fn cursor_accepts_native_until_and_preserves_legacy_before() {
        use super::parse_cursor;
        assert_eq!(parse_cursor("123").unwrap().until, 123);
        assert_eq!(parse_cursor("1970-01-01T00:02:04Z").unwrap().until, 123);
        assert!(parse_cursor("1970-01-01T00:00:00Z").is_err());
        assert!(parse_cursor("invalid").is_err());
        assert!(parse_cursor("123:not-an-id").is_err());
        let token = format!("123:{}", "a".repeat(64));
        assert_eq!(parse_cursor(&token).unwrap().seen, ["a".repeat(64)]);
    }

    #[test]
    fn continuation_flags_parse() {
        use clap::Parser;
        for args in [
            vec![
                "nstr",
                "timeline",
                "--cursor",
                "123",
                "--exclude-author",
                "abc",
            ],
            vec!["nstr", "author", "abc", "--cursor", "123"],
        ] {
            assert!(crate::Cli::try_parse_from(args).is_ok());
        }
    }
}

#[cfg(test)]
mod relay_position_tests {
    use super::*;
    use clap::Parser;

    fn effective(args: &[&str]) -> Command {
        let cli = crate::Cli::try_parse_from(args).unwrap();
        cli.command.unwrap().with_relays(cli.relays).unwrap()
    }

    #[test]
    fn relay_position_preserves_read_overrides_and_order() {
        for command in ["note", "thread", "author", "search", "download"] {
            for args in [
                vec!["nstr", "--relay", "ws://localhost:1", command, "id"],
                vec!["nstr", command, "id", "--relay", "ws://localhost:1"],
            ] {
                let (Command::Note { read_relays, .. }
                | Command::Thread { read_relays, .. }
                | Command::Author { read_relays, .. }
                | Command::Search { read_relays, .. }
                | Command::Download { read_relays, .. }) = effective(&args)
                else {
                    panic!("expected a read command");
                };
                assert_eq!(read_relays.relays, ["ws://localhost:1"]);
            }
        }
        let Command::Note { read_relays, .. } = effective(&[
            "nstr",
            "--relay",
            "ws://localhost:1",
            "note",
            "id",
            "--relay",
            "ws://localhost:2",
        ]) else {
            panic!("expected note")
        };
        assert_eq!(read_relays.relays, ["ws://localhost:1", "ws://localhost:2"]);
    }

    #[test]
    fn unsupported_top_level_relays_fail_before_loading_an_account() {
        for args in [
            vec!["accounts"],
            vec!["post", "hello", "--dry-run"],
            vec!["login"],
            vec!["timeline"],
        ] {
            let mut input = vec!["nstr", "--relay", "ws://localhost:1"];
            input.extend(args);
            let cli = crate::Cli::try_parse_from(input).unwrap();
            let Err(error) = cli.command.unwrap().with_relays(cli.relays) else {
                panic!("relay override was silently discarded");
            };
            assert_eq!(error.status, 1);
        }
        assert!(matches!(
            effective(&["nstr", "login", "--relay", "ws://localhost:1"]),
            Command::Login { .. }
        ));
    }
}
