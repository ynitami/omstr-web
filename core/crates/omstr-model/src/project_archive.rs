use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::event::{Event, UnderlayID};
use crate::migrations::as_int;
use crate::project_format::{ProjectEncodeError, ProjectFormat, ProjectFormatError};

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectArchive {
    pub event: Event,
    pub maps: BTreeMap<UnderlayID, Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveWriteError {
    Encode(ProjectEncodeError),
    UnknownUnderlay(UnderlayID),
    UnsafeUnderlayID(UnderlayID),
    TooLarge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveReadError {
    NotAZip,
    Truncated,
    Corrupt(String),
    Unsupported(String),
    UnsafeName(String),
    DuplicateName(String),
    CrcMismatch(String),
    TooLarge(String),
    MissingManifest,
    UnreadableManifest(String),
    NewerArchiveVersion { found: i64, supported: i64 },
    MissingEntry(String),
    Project(ProjectFormatError),
    InvalidArchiveVersion { found: i64 },
    RepeatedEntry(String),
    TooLargeInTotal,
    UnknownUnderlay(String),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    archive_version: i64,
    project: String,
    maps: BTreeMap<String, String>,
}

const LOCAL_HEADER: u32 = 0x0403_4b50;
const CENTRAL_HEADER: u32 = 0x0201_4b50;
const END_OF_CENTRAL_DIRECTORY: u32 = 0x0605_4b50;
const END_RECORD_LENGTH: usize = 22;
const LOCAL_FIXED_FIELDS: usize = 22;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;
const UTF8_NAMES: u16 = 1 << 11;
const ENCRYPTED: u16 = 1;
const STRONGLY_ENCRYPTED: u16 = 1 << 6;
const VERSION_NEEDED: u16 = 20;
const FIXED_TIME: u16 = 0;
const FIXED_DATE: u16 = (1 << 5) | 1;
const DEFLATE_LEVEL: u8 = 6;
const LARGEST_ENTRY: u64 = 1 << 30;
const LARGEST_TOTAL: u64 = 1 << 30;
const IGNORED_FOLDER: &str = "__MACOSX";

impl ProjectArchive {
    pub const ARCHIVE_VERSION: i64 = 1;
    pub const MANIFEST_NAME: &'static str = "manifest.json";
    pub const MAPS_FOLDER: &'static str = "maps";

    pub fn write(event: &Event, maps: &BTreeMap<UnderlayID, Vec<u8>>) -> Result<Vec<u8>, ArchiveWriteError> {
        let project = ProjectFormat::encode(event).map_err(ArchiveWriteError::Encode)?;
        let mut manifest = Manifest {
            archive_version: ProjectArchive::ARCHIVE_VERSION,
            project: ProjectFormat::FILE_NAME.to_string(),
            maps: BTreeMap::new(),
        };
        let mut map_entries = Vec::new();
        for (id, bytes) in maps {
            let underlay = event.underlay(id).ok_or_else(|| ArchiveWriteError::UnknownUnderlay(id.clone()))?;
            if !is_safe_component(id.raw_value()) {
                return Err(ArchiveWriteError::UnsafeUnderlayID(id.clone()));
            }
            let name = format!("{}/{}{}", ProjectArchive::MAPS_FOLDER, id.raw_value(), extension_of(&underlay.relative_path));
            manifest.maps.insert(id.raw_value().to_string(), name.clone());
            map_entries.push((name, bytes.as_slice()));
        }
        let mut manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(|_| ArchiveWriteError::TooLarge)?;
        manifest_bytes.push(b'\n');
        let mut entries: Vec<(String, &[u8])> = vec![
            (ProjectFormat::FILE_NAME.to_string(), project.as_slice()),
            (ProjectArchive::MANIFEST_NAME.to_string(), manifest_bytes.as_slice()),
        ];
        entries.extend(map_entries);
        ZipWriter::write(&entries).ok_or(ArchiveWriteError::TooLarge)
    }

    pub fn read(bytes: &[u8]) -> Result<ProjectArchive, ArchiveReadError> {
        let zip = ZipReader::open(bytes)?;
        let manifest = zip.manifest()?;
        zip.refuse_repeated_or_too_large(&manifest)?;
        let project = zip.entry(&manifest.project)?;
        let event = ProjectFormat::decode(&project).map_err(ArchiveReadError::Project)?;
        if let Some(id) = manifest.maps.keys().find(|id| event.underlay(&UnderlayID::new(id.as_str())).is_none()) {
            return Err(ArchiveReadError::UnknownUnderlay(id.clone()));
        }
        let mut maps = BTreeMap::new();
        for (id, name) in &manifest.maps {
            maps.insert(UnderlayID::new(id.clone()), zip.entry(name)?);
        }
        Ok(ProjectArchive { event, maps })
    }
}

fn extension_of(relative_path: &str) -> String {
    let file_name = relative_path.rsplit(['/', '\\']).next().unwrap_or("");
    match file_name.rfind('.') {
        Some(dot) if dot > 0 && is_safe_component(&file_name[dot + 1..]) => file_name[dot..].to_string(),
        _ => String::new(),
    }
}

fn is_safe_component(component: &str) -> bool {
    !component.is_empty()
        && component != "."
        && component != ".."
        && !component.contains(['/', '\\', '\0', ':'])
}

fn is_safe_name(name: &str) -> bool {
    !name.starts_with('/') && name.split('/').all(is_safe_component)
}

pub struct ZipWriter;

impl ZipWriter {
    pub fn write(entries: &[(String, &[u8])]) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = u32::try_from(out.len()).ok()?;
            let compressed = miniz_oxide::deflate::compress_to_vec(data, DEFLATE_LEVEL);
            let crc = crc32fast::hash(data);
            let name_length = u16::try_from(name.len()).ok()?;
            let compressed_size = u32::try_from(compressed.len()).ok()?;
            let size = u32::try_from(data.len()).ok()?;
            if compressed_size == u32::MAX || size == u32::MAX {
                return None;
            }
            put_u32(&mut out, LOCAL_HEADER);
            put_u16(&mut out, VERSION_NEEDED);
            put_u16(&mut out, UTF8_NAMES);
            put_u16(&mut out, DEFLATED);
            put_u16(&mut out, FIXED_TIME);
            put_u16(&mut out, FIXED_DATE);
            put_u32(&mut out, crc);
            put_u32(&mut out, compressed_size);
            put_u32(&mut out, size);
            put_u16(&mut out, name_length);
            put_u16(&mut out, 0);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&compressed);

            put_u32(&mut central, CENTRAL_HEADER);
            put_u16(&mut central, VERSION_NEEDED);
            put_u16(&mut central, VERSION_NEEDED);
            put_u16(&mut central, UTF8_NAMES);
            put_u16(&mut central, DEFLATED);
            put_u16(&mut central, FIXED_TIME);
            put_u16(&mut central, FIXED_DATE);
            put_u32(&mut central, crc);
            put_u32(&mut central, compressed_size);
            put_u32(&mut central, size);
            put_u16(&mut central, name_length);
            put_u16(&mut central, 0);
            put_u16(&mut central, 0);
            put_u16(&mut central, 0);
            put_u16(&mut central, 0);
            put_u32(&mut central, 0);
            put_u32(&mut central, offset);
            central.extend_from_slice(name.as_bytes());
        }
        let count = u16::try_from(entries.len()).ok().filter(|count| *count < u16::MAX)?;
        let central_offset = u32::try_from(out.len()).ok()?;
        let central_size = u32::try_from(central.len()).ok()?;
        if central_offset == u32::MAX || central_size == u32::MAX {
            return None;
        }
        out.extend_from_slice(&central);
        put_u32(&mut out, END_OF_CENTRAL_DIRECTORY);
        put_u16(&mut out, 0);
        put_u16(&mut out, 0);
        put_u16(&mut out, count);
        put_u16(&mut out, count);
        put_u32(&mut out, central_size);
        put_u32(&mut out, central_offset);
        put_u16(&mut out, 0);
        Some(out)
    }
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    fn at(bytes: &'a [u8], position: usize) -> Cursor<'a> {
        Cursor { bytes, position }
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], ArchiveReadError> {
        let end = self.position.checked_add(length).ok_or(ArchiveReadError::Truncated)?;
        let slice = self.bytes.get(self.position..end).ok_or(ArchiveReadError::Truncated)?;
        self.position = end;
        Ok(slice)
    }

    fn u16(&mut self) -> Result<u16, ArchiveReadError> {
        let slice = self.take(2)?;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    }

    fn u32(&mut self) -> Result<u32, ArchiveReadError> {
        let slice = self.take(4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }
}

struct ZipEntry {
    name: String,
    flags: u16,
    method: u16,
    crc: u32,
    compressed_size: u32,
    size: u32,
    local_offset: u32,
}

struct ZipReader<'a> {
    bytes: &'a [u8],
    data_end: usize,
    entries: HashMap<String, ZipEntry>,
}

impl<'a> ZipReader<'a> {
    fn open(bytes: &'a [u8]) -> Result<ZipReader<'a>, ArchiveReadError> {
        let end_record = ZipReader::find_end_record(bytes)?;
        let mut cursor = Cursor::at(bytes, end_record + 4);
        let disk = cursor.u16()?;
        let central_disk = cursor.u16()?;
        let entries_on_disk = cursor.u16()?;
        let entry_count = cursor.u16()?;
        let central_size = cursor.u32()?;
        let central_offset = cursor.u32()?;
        if entry_count == u16::MAX || central_size == u32::MAX || central_offset == u32::MAX {
            return Err(ArchiveReadError::Unsupported("ZIP64".to_string()));
        }
        if disk != 0 || central_disk != 0 || entries_on_disk != entry_count {
            return Err(ArchiveReadError::Unsupported("a zip split over several disks".to_string()));
        }
        let central_start = central_offset as usize;
        let central_end = central_start.checked_add(central_size as usize).ok_or(ArchiveReadError::Truncated)?;
        if central_end > end_record {
            return Err(ArchiveReadError::Truncated);
        }
        let mut cursor = Cursor::at(&bytes[..central_end], central_start);
        let mut names = Vec::new();
        for _ in 0..entry_count {
            names.push(ZipReader::central_entry(&mut cursor)?);
        }
        let mut entries = HashMap::new();
        for entry in ZipReader::without_top_folder(names)? {
            if entries.contains_key(&entry.name) {
                return Err(ArchiveReadError::DuplicateName(entry.name));
            }
            entries.insert(entry.name.clone(), entry);
        }
        Ok(ZipReader { bytes, data_end: central_start, entries })
    }

    fn find_end_record(bytes: &[u8]) -> Result<usize, ArchiveReadError> {
        if bytes.len() < END_RECORD_LENGTH {
            return Err(ArchiveReadError::NotAZip);
        }
        let earliest = bytes.len().saturating_sub(END_RECORD_LENGTH + usize::from(u16::MAX));
        (earliest..=bytes.len() - END_RECORD_LENGTH)
            .rev()
            .find(|&position| {
                let signature = u32::from_le_bytes([bytes[position], bytes[position + 1], bytes[position + 2], bytes[position + 3]]);
                let comment = usize::from(u16::from_le_bytes([bytes[position + 20], bytes[position + 21]]));
                signature == END_OF_CENTRAL_DIRECTORY && position + END_RECORD_LENGTH + comment == bytes.len()
            })
            .ok_or(ArchiveReadError::NotAZip)
    }

    fn central_entry(cursor: &mut Cursor<'_>) -> Result<ZipEntry, ArchiveReadError> {
        if cursor.u32()? != CENTRAL_HEADER {
            return Err(ArchiveReadError::Corrupt("a central directory entry has the wrong signature".to_string()));
        }
        cursor.take(4)?;
        let flags = cursor.u16()?;
        let method = cursor.u16()?;
        cursor.take(4)?;
        let crc = cursor.u32()?;
        let compressed_size = cursor.u32()?;
        let size = cursor.u32()?;
        let name_length = usize::from(cursor.u16()?);
        let extra_length = usize::from(cursor.u16()?);
        let comment_length = usize::from(cursor.u16()?);
        cursor.take(8)?;
        let local_offset = cursor.u32()?;
        let name = String::from_utf8_lossy(cursor.take(name_length)?).into_owned();
        cursor.take(extra_length)?;
        cursor.take(comment_length)?;
        if compressed_size == u32::MAX || size == u32::MAX || local_offset == u32::MAX {
            return Err(ArchiveReadError::Unsupported("ZIP64".to_string()));
        }
        Ok(ZipEntry { name, flags, method, crc, compressed_size, size, local_offset })
    }

    fn without_top_folder(entries: Vec<ZipEntry>) -> Result<Vec<ZipEntry>, ArchiveReadError> {
        let mut files = Vec::new();
        for entry in entries {
            if !is_safe_name(entry.name.trim_end_matches('/')) {
                return Err(ArchiveReadError::UnsafeName(entry.name));
            }
            let ignored = entry.name.split('/').next() == Some(IGNORED_FOLDER);
            if !ignored && !entry.name.ends_with('/') {
                files.push(entry);
            }
        }
        if files.iter().any(|entry| entry.name == ProjectArchive::MANIFEST_NAME) {
            return Ok(files);
        }
        let top = files.first().and_then(|entry| entry.name.split_once('/')).map(|(top, _)| format!("{top}/"));
        match top {
            Some(top) if files.iter().all(|entry| entry.name.starts_with(&top)) => Ok(files
                .into_iter()
                .map(|entry| ZipEntry { name: entry.name[top.len()..].to_string(), ..entry })
                .collect()),
            _ => Err(ArchiveReadError::MissingManifest),
        }
    }

    fn manifest(&self) -> Result<Manifest, ArchiveReadError> {
        let bytes = self.entry(ProjectArchive::MANIFEST_NAME).map_err(|error| match error {
            ArchiveReadError::MissingEntry(_) => ArchiveReadError::MissingManifest,
            other => other,
        })?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| ArchiveReadError::UnreadableManifest(error.to_string()))?;
        let version = value
            .get("archiveVersion")
            .and_then(as_int)
            .ok_or_else(|| ArchiveReadError::UnreadableManifest("archiveVersion is missing".to_string()))?;
        if version < 1 {
            return Err(ArchiveReadError::InvalidArchiveVersion { found: version });
        }
        if version > ProjectArchive::ARCHIVE_VERSION {
            return Err(ArchiveReadError::NewerArchiveVersion { found: version, supported: ProjectArchive::ARCHIVE_VERSION });
        }
        let manifest: Manifest =
            serde_json::from_value(value).map_err(|error| ArchiveReadError::UnreadableManifest(error.to_string()))?;
        for name in std::iter::once(&manifest.project).chain(manifest.maps.values()) {
            if !is_safe_name(name) {
                return Err(ArchiveReadError::UnsafeName(name.clone()));
            }
        }
        Ok(manifest)
    }

    fn refuse_repeated_or_too_large(&self, manifest: &Manifest) -> Result<(), ArchiveReadError> {
        let mut referenced: HashSet<&str> = HashSet::from([ProjectArchive::MANIFEST_NAME]);
        let mut total: u64 = 0;
        for name in std::iter::once(&manifest.project).chain(manifest.maps.values()) {
            if !referenced.insert(name.as_str()) {
                return Err(ArchiveReadError::RepeatedEntry(name.clone()));
            }
            total += self.entries.get(name).map_or(0, |entry| u64::from(entry.size));
        }
        if total > LARGEST_TOTAL {
            return Err(ArchiveReadError::TooLargeInTotal);
        }
        Ok(())
    }

    fn entry(&self, name: &str) -> Result<Vec<u8>, ArchiveReadError> {
        let entry = self.entries.get(name).ok_or_else(|| ArchiveReadError::MissingEntry(name.to_string()))?;
        if entry.flags & (ENCRYPTED | STRONGLY_ENCRYPTED) != 0 {
            return Err(ArchiveReadError::Unsupported(format!("{name} is encrypted")));
        }
        if u64::from(entry.size) > LARGEST_ENTRY {
            return Err(ArchiveReadError::TooLarge(name.to_string()));
        }
        let mut cursor = Cursor::at(&self.bytes[..self.data_end], entry.local_offset as usize);
        if cursor.u32()? != LOCAL_HEADER {
            return Err(ArchiveReadError::Corrupt(format!("the local header of {name} has the wrong signature")));
        }
        cursor.take(LOCAL_FIXED_FIELDS)?;
        let name_length = usize::from(cursor.u16()?);
        let extra_length = usize::from(cursor.u16()?);
        cursor.take(name_length)?;
        cursor.take(extra_length)?;
        let stored = cursor.take(entry.compressed_size as usize)?;
        let data = match entry.method {
            STORED => stored.to_vec(),
            DEFLATED => miniz_oxide::inflate::decompress_to_vec_with_limit(stored, entry.size as usize)
                .map_err(|_| ArchiveReadError::Corrupt(format!("{name} does not inflate to its recorded size")))?,
            other => return Err(ArchiveReadError::Unsupported(format!("{name} uses compression method {other}"))),
        };
        if data.len() != entry.size as usize {
            return Err(ArchiveReadError::Corrupt(format!("{name} is not its recorded size")));
        }
        if crc32fast::hash(&data) != entry.crc {
            return Err(ArchiveReadError::CrcMismatch(name.to_string()));
        }
        Ok(data)
    }
}
