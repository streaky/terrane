"""Submit a commit's Terrane lockfiles without running code from the checkout."""

import datetime
import http.client
import json
import os
import subprocess
import tomllib
from urllib.parse import quote, urlsplit


LOCK = 'terrane-dependencies.lock'
REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index'
ROOT = 'terrane_dependency_projection'


def manifest(path, data):
    lock = tomllib.loads(data.decode())
    packages = lock['package']
    if lock.get('version') not in (3, 4) or not isinstance(packages, list):
        raise ValueError('unsupported Cargo lockfile')
    aliases = {}
    local_ids = {}
    urls = {}
    roots = []
    for index, package in enumerate(packages):
        name, version = package['name'], package['version']
        source = package.get('source')
        keys = [name, f'{name} {version}']
        if source:
            keys.append(f'{name} {version} ({source})')
        else:
            # Cargo omits the source suffix for the local member of a collision.
            local_ids[f'{name} {version}'] = index
        for key in keys:
            aliases[key] = None if key in aliases else index
        if source == REGISTRY:
            urls[index] = f'pkg:cargo/{quote(name, safe="")}@{quote(version, safe="")}'
        elif not source and name == ROOT:
            roots.append(index)
    aliases.update(local_ids)

    root = roots[0] if len(roots) == 1 else None
    resolved = {url: {'package_url': url, 'dependencies': []} for url in urls.values()}
    if root is not None:
        for entry in resolved.values():
            entry['relationship'] = 'indirect'

    for index, package in enumerate(packages):
        parent = urls.get(index)
        for key in package.get('dependencies', []):
            child = aliases.get(key)
            if child is None:
                raise ValueError(f'ambiguous or missing Cargo dependency {key!r}')
            url = urls.get(child)
            if url is None:
                continue
            if index == root:
                resolved[url]['relationship'] = 'direct'
            elif parent is not None:
                resolved[parent]['dependencies'].append(url)
    return {'name': path, 'file': {'source_location': path}, 'resolved': resolved}


def manifests(sha):
    # Read committed blobs, not working-tree files or symlink targets. In particular
    # this cannot capture untracked packages, build caches, or a different checkout.
    tree = subprocess.check_output(['git', 'ls-tree', '-rz', '--full-tree', sha])
    result = {}
    for record in tree.split(b'\0'):
        if not record:
            continue
        meta, name = record.split(b'\t', 1)
        if name.rsplit(b'/', 1)[-1] != LOCK.encode():
            continue
        mode, _, oid = meta.split()
        path = name.decode()
        if mode not in (b'100644', b'100755'):
            raise ValueError(f'{path!r} must be a regular tracked file')
        data = subprocess.check_output(['git', 'cat-file', 'blob', oid])
        try:
            result[path] = manifest(path, data)
        except (KeyError, TypeError, ValueError) as error:
            raise ValueError(f'invalid lockfile {path!r}: {error}') from error
    return result


def submit(snapshot, api_url, repository, token):
    api = urlsplit(api_url)
    if api.scheme != 'https' or not api.netloc:
        raise ValueError('GitHub API URL must use HTTPS')
    conn = http.client.HTTPSConnection(api.netloc, timeout=60)
    try:
        conn.request('POST', f'{api.path.rstrip("/")}/repos/{repository}/dependency-graph/snapshots',
                     body=json.dumps(snapshot).encode(), headers={
                         'Accept': 'application/vnd.github+json', 'Content-Type': 'application/json',
                         'Authorization': f'Bearer {token}', 'User-Agent': 'terrane-lockfiles',
                         'X-GitHub-Api-Version': '2022-11-28',
                     })
        response = conn.getresponse()
        if response.status != 201:
            raise RuntimeError(f'GitHub rejected dependency snapshot: HTTP {response.status}; '
                               f'request ID {response.getheader("X-GitHub-Request-Id")}')
    finally:
        conn.close()


def main():
    env = os.environ
    sha = env['GITHUB_SHA']
    files = manifests(sha)
    snapshot = {
        'version': 0, 'sha': sha, 'ref': env['GITHUB_REF'],
        'scanned': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'job': {'id': env['GITHUB_RUN_ID'], 'correlator': f'{env["GITHUB_WORKFLOW"]}:{env["GITHUB_JOB"]}'},
        'detector': {'name': 'terrane-lockfiles', 'version': '1', 'url': 'https://github.com/streaky/terrane'},
        'manifests': files,
    }
    submit(snapshot, env['GITHUB_API_URL'], env['GITHUB_REPOSITORY'], env['GH_TOKEN'])
    print(f'Submitted {len(files)} Terrane lockfiles for {sha}.')


if __name__ == '__main__':
    main()
