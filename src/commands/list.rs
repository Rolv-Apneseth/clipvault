use std::{
    borrow::Cow,
    io::{
        BufWriter,
        StdoutLock,
        Write,
        stdout,
    },
    num::NonZero,
    path::Path,
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
    thread,
    time::{
        Duration,
        SystemTime,
    },
};

use clap::ValueEnum;
use content_inspector::ContentType;
use image::GenericImageView;
use miette::{
    Context,
    IntoDiagnostic,
    Result,
};

use super::SEPARATOR;
use crate::{
    cli::ListArgs,
    database::{
        data::ClipboardEntry,
        init_db,
        queries::get_all_entries,
    },
    utils::{
        decode_image,
        get_mimetype,
        human_bytes,
        ignore_broken_pipe,
        truncate,
    },
};

#[derive(Debug, Clone, clap::ValueEnum, PartialEq, Eq, Hash)]
pub enum ListField {
    Id,
    Preview,
    Size,
    LastUpdated,
}

#[tracing::instrument()]
fn preview_text(entry: &ClipboardEntry) -> String {
    String::from_utf8_lossy(&entry.content)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[tracing::instrument()]
fn preview_binary(entry: &ClipboardEntry) -> String {
    // Human readable representation of the byte count of the binary data
    let byte_count = human_bytes(entry.content_size);

    let Some(mimetype) = entry.mimetype.as_ref() else {
        return format!("[[ binary data {byte_count} ]]");
    };

    if let Some(extra_preview_data) = entry.extra_preview_data.as_ref() {
        format!("[[ binary data {byte_count} {mimetype} {extra_preview_data} ]]")
    } else {
        format!("[[ binary data {byte_count} {mimetype} ]]")
    }
}

#[tracing::instrument()]
fn output(entry: &ClipboardEntry, width: usize, fields: &[ListField]) -> String {
    let mut entry = Cow::Borrowed(entry);
    let mut output = Vec::with_capacity(fields.len());

    // Fallback for entries created with clipvault v1.1.1 and older, which would
    // not have some of the additional preview data stored in the DB
    let content_type = entry.content_type.unwrap_or_else(|| {
        let entry = entry.to_mut();

        let content_type = content_inspector::inspect(&entry.content);
        entry.content_type = Some(content_type);

        if content_type.is_binary() {
            if let Some((img_mimetype, img)) = decode_image(&entry.content) {
                let (w, h) = img.dimensions();
                entry.extra_preview_data = Some(format!("{w}x{h}"));
                entry.mimetype = Some(img_mimetype.into());
            } else if let Some(content_mimetype) = get_mimetype(&entry.content) {
                entry.mimetype = Some(content_mimetype);
            }
        }

        content_type
    });

    for field in fields {
        match field {
            ListField::Id => output.push(entry.id.to_string()),
            ListField::Size => output.push(human_bytes(entry.content_size)),
            ListField::LastUpdated => output.push(
                humantime::format_rfc3339_seconds(
                    SystemTime::UNIX_EPOCH
                        .checked_add(Duration::from_secs(entry.last_updated))
                        .unwrap_or_else(|| {
                            tracing::error!("last updated time too large - could not represent it as a SystemTime");
                            SystemTime::UNIX_EPOCH
                        })
                )
                .to_string(),
            ),
            ListField::Preview => {
                output.push(truncate(
                    match content_type {
                        ContentType::BINARY => preview_binary(entry.as_ref()),
                        ContentType::UTF_8 => preview_text(entry.as_ref()),
                        ContentType::UTF_8_BOM => {
                            // Remove BOM so remaining data can be parsed as regular UTF-8
                            entry.to_mut().content.drain(..3);
                            preview_text(&entry)
                        }
                        _ => String::from("[[ Non-UTF-8 text ]]"),
                    },
                    width,
                ))
            }
        }
    }

    output.join(SEPARATOR)
}

#[tracing::instrument(skip(path_db))]
fn execute_inner(path_db: &Path, args: ListArgs, show_output: bool) -> Result<()> {
    let ListArgs {
        max_preview_width,
        reverse,
        fields,
    } = args;

    // Filter out duplicate fields
    let fields: Vec<ListField> = {
        let mut unique = Vec::with_capacity(fields.len());
        for field in fields.into_iter() {
            if unique.contains(&field) {
                tracing::warn!(
                    "Ignoring duplicate field: {}",
                    field.to_possible_value().unwrap_or_default().get_name()
                );
            } else {
                unique.push(field);
            }
        }
        unique
    };

    let preview_width = if max_preview_width == 0 {
        tracing::debug!("preview width limit disabled");
        usize::MAX
    } else {
        max_preview_width
    };

    // Database only needed to get the entries - avoid locking
    let entries = {
        let conn = init_db(path_db)?;
        let mut entries = get_all_entries(&conn, preview_width)?;
        if reverse {
            entries.reverse();
        }

        entries
    };
    tracing::debug!("entries count: {}", entries.len());

    if entries.is_empty() {
        return Ok(());
    }

    let num_threads: usize = thread::available_parallelism()
        .unwrap_or(NonZero::new(1).unwrap())
        .into();

    // Write previews to STDOUT
    let stdout = stdout();
    let stdout = stdout.lock();
    let mut writer = BufWriter::with_capacity(12 * 1024, stdout);

    // Use multiple threads to generate entry previews, if multiple threads are
    // available
    if num_threads == 1 {
        for entry in entries.iter() {
            let entry = output(entry, preview_width, &fields).into_bytes();
            if show_output {
                write_output(&mut writer, &entry)?;
            }
        }
    } else {
        writer = thread::scope::<_, Result<BufWriter<StdoutLock>>>(move |s| {
            let len = entries.len();
            let (tx, mut rx) = ordered_channel::bounded(len);
            let data = Arc::new((AtomicUsize::new(0), entries));

            for _ in 0..num_threads {
                let tx = tx.clone();
                let data = Arc::clone(&data);
                let fields = fields.clone();
                s.spawn(move || {
                    let (index, entries) = data.as_ref();
                    while let i = index.fetch_add(1, Ordering::Relaxed)
                        && i < entries.len()
                    {
                        tx.send(i, output(&entries[i], preview_width, &fields).into_bytes())
                            .expect("channel shouldn't be closed");
                    }
                });
            }
            drop(tx);

            while let Ok(entry) = rx.recv() {
                if show_output {
                    write_output(&mut writer, &entry)?;
                }
            }

            Ok(writer)
        })?;
    };

    // Flush all remaining output in the buffered writer
    ignore_broken_pipe(writer.flush())
        .into_diagnostic()
        .context("failed to flush STDOUT")
}

fn write_output(writer: &mut BufWriter<StdoutLock>, entry: &[u8]) -> Result<()> {
    writer
        .write(entry)
        .into_diagnostic()
        .context("failed to write to STDOUT")?;
    writer
        .write(b"\n")
        .map(|_| ())
        .into_diagnostic()
        .context("failed to write to STDOUT")
}

#[tracing::instrument(skip(path_db))]
pub fn execute(path_db: &Path, args: ListArgs) -> Result<()> {
    execute_inner(path_db, args, true)
}

#[doc(hidden)]
#[tracing::instrument(skip(path_db))]
pub fn execute_without_output(path_db: &Path, args: ListArgs) -> Result<()> {
    assert!(
        !cfg!(debug_assertions),
        "Not intended to run in production code"
    );
    execute_inner(path_db, args, false)
}
