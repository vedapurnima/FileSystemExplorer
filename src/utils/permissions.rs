use std::fs::Metadata;

pub fn format(metadata: &Metadata) -> String {
    let mut perms = String::new();
    let permissions = metadata.permissions();

    perms.push(if permissions.readonly() { 'r' } else { 'w' });
    perms.push('x'); // pretend execute always allowed (simple version)
    perms.push('-');

    perms
}
