const byId = id => document.getElementById(id);
const source = JSON.parse(byId('scoreboard-data').textContent);
const statuses = {P: 'passed', F: 'failed', I: 'ignored'};
const tones = {passed: 'var(--pass)', failed: 'var(--fail)', ignored: 'var(--skip)'};

async function readFile(path) {
    if (source.files) return source.files[path];
    if (location.protocol === 'file:') {
        throw new Error('Serve this directory over HTTP or generate an offline copy with --standalone.');
    }
    const response = await fetch(`${source.root}/${path}`);
    if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
    return response.text();
}

// Names and targets may include commas and escaped double quotes. Timing
// records contain only positive IDs, integer microseconds and a status code.
function catalogue(text) {
    const tests = new Map();
    const lines = text.trimEnd().split(/\r?\n/);
    if (lines.shift() !== 'id,target,kind,name,active') throw new Error('Invalid test catalogue');
    for (const line of lines) {
        const fields = line.match(/(?:"(?:[^"]|"")*"|[^,\"]+)/g);
        if (fields?.length !== 5) throw new Error('Invalid test record');
        const [id, target, , name, active] = fields.map(field => field.startsWith('"')
            ? field.slice(1, -1).replaceAll('""', '"') : field);
        tests.set(id, active === '1' ? {target, name, history: []} : null);
    }
    return tests;
}

async function load() {
    const [manifest, names] = await Promise.all([readFile('runs.yaml'), readFile('tests.csv')]);
    const {runs, metadata} = JSON.parse(manifest);
    const tests = catalogue(names);
    const snapshots = runs.filter(run => run.samples != null);
    const files = await Promise.all(snapshots.map(run => readFile(`timings/${String(run.id).padStart(6, '0')}.csv`)));
    snapshots.forEach((run, index) => {
        const lines = files[index].trimEnd().split(/\r?\n/);
        if (lines.shift() !== 'test_id,microseconds,status' || lines.length !== run.samples) {
            throw new Error(`Incomplete timing data for run ${run.id}`);
        }
        for (const line of lines) {
            const [id, us, code] = line.split(',');
            const test = tests.get(id);
            if (test === null) continue; // Retired, but still referenced by this snapshot.
            if (!test || !Object.hasOwn(statuses, code) || !/^\d+$/.test(us)) {
                throw new Error(`Invalid timing data for run ${run.id}`);
            }
            test.history.push(Number(us) / 1e6);
            test.status = statuses[code];
            test.measured = run.measured_at;
        }
    });
    const active = [...tests.values()].filter(Boolean);
    for (const test of active) {
        if (!test.history.length) throw new Error(`Missing measurements for ${test.name}`);
        test.history = test.history.slice(-metadata.history_limit);
        test.seconds = test.history.at(-1);
        test.delta = test.history.length > 1 ? test.seconds - test.history.at(-2) : null;
    }
    show(active, runs.at(-1));
}

function seconds(value) {
    const magnitude = Math.abs(value);
    return magnitude < 1 ? `${(value * 1000).toFixed(magnitude < .01 ? 2 : 1)} ms` : `${value.toFixed(3)} s`;
}

function escapeHtml(text) {
    const node = document.createElement('span');
    node.textContent = text;
    return node.innerHTML;
}

function spark(values) {
    const max = Math.max(...values, .000001);
    const points = values.map((v, i) => `${values.length === 1 ? 75 : i * 150 / (values.length - 1)},${27 - v / max * 25}`).join(' ');
    return `<svg class="spark" viewBox="0 0 150 28" aria-label="timing history"><polyline fill="none" stroke="var(--accent)" stroke-width="2" points="${points}"/></svg>`;
}

function row(test) {
    const change = test.delta;
    const label = change == null ? 'new' : `${change > 0 ? '+' : ''}${seconds(change)}`;
    return `<tr><td><div class="name">${escapeHtml(test.name)}</div><div class="target">${escapeHtml(test.target)}</div></td>
        <td><span class="status" style="--tone:${tones[test.status]}">${test.status}</span></td>
        <td class="time">${seconds(test.seconds)}</td>
        <td class="delta ${change == null ? '' : change > 0 ? 'slower' : 'faster'}">${label}</td>
        <td>${spark(test.history)}</td><td class="target">${escapeHtml(test.measured)}</td></tr>`;
}

function show(tests, latest) {
    const search = byId('search'), status = byId('status'), sort = byId('sort');
    const order = {
        slow: (a, b) => b.seconds - a.seconds,
        name: (a, b) => a.name.localeCompare(b.name),
        delta: (a, b) => (b.delta ?? -Infinity) - (a.delta ?? -Infinity),
    };
    byId('stamp').textContent = latest ? `Latest run ${latest.measured_at}` : '';
    function render() {
        const query = search.value.trim().toLowerCase();
        const visible = tests.filter(t => (!query || `${t.name} ${t.target}`.toLowerCase().includes(query))
            && (!status.value || t.status === status.value)).sort(order[sort.value]);
        byId('rows').innerHTML = visible.map(row).join('');
        byId('empty').hidden = visible.length !== 0;
        const slowest = visible.reduce((max, t) => Math.max(max, t.seconds), 0);
        byId('metrics').innerHTML = [[tests.length, 'Tracked tests'], [latest?.measured_tests || 0, 'Latest run'],
            [seconds(latest?.test_seconds || 0), 'Serial test time'], [seconds(slowest), 'Slowest visible']]
            .map(([value, label]) => `<article class="metric"><strong>${value}</strong><span>${label}</span></article>`).join('');
    }
    search.addEventListener('input', render);
    status.addEventListener('change', render);
    sort.addEventListener('change', render);
    byId('reset').addEventListener('click', () => {
        search.value = status.value = '';
        sort.value = 'slow';
        render();
    });
    render();
}

byId('stamp').textContent = 'Loading measurements…';
load().catch(error => { byId('stamp').textContent = `Cannot load scoreboard: ${error.message}`; });
