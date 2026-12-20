import React, {useEffect, useState} from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';

const platforms = ['Windows', 'Macos', 'Linux'];
type Row = [string, Map<string, number>];

function readResults(raw: string): Row[] {
    // The benchmark action publishes a JavaScript assignment. Only parse its JSON payload.
    const json = raw.replace(/^\s*window\.BENCHMARK_DATA\s*=\s*/, '').replace(/;\s*$/, '');
    const runs = JSON.parse(json)?.entries?.['Calivene Benchmark'];
    if (!Array.isArray(runs)) return [];

    const results = new Map<string, Map<string, number>>();
    for (const run of runs) {
        if (!Array.isArray(run?.benches)) continue;
        for (const bench of run.benches) {
            if (typeof bench?.name !== 'string' || !Number.isFinite(bench.value)) continue;
            try {
                const {platform, ...test} = JSON.parse(bench.name);
                if (!platforms.includes(platform)) continue;
                const key = JSON.stringify(test);
                const values = results.get(key) ?? new Map<string, number>();
                values.set(platform, bench.value);
                results.set(key, values);
            } catch {
                // Ignore malformed names without dropping the other measurements.
                continue;
            }
        }
    }
    return Array.from(results).sort(([a], [b]) => a.localeCompare(b));
}

export default function Dashboard() {
    const dataUrl = useBaseUrl('dev/bench/data.js');
    const [rows, setRows] = useState<Row[] | null>(null);

    useEffect(() => {
        const controller = new AbortController();
        fetch(dataUrl, {mode: 'same-origin', redirect: 'error', signal: controller.signal})
            .then(async response => response.ok ? readResults(await response.text()) : [])
            .catch(() => [])
            .then(results => {
                if (!controller.signal.aborted) setRows(results);
            });
        return () => controller.abort();
    }, [dataUrl]);

    return (
        <Layout title="Performance benchmarks">
            <main className="container margin-vert--lg">
                <h1>Calivene benchmarks</h1>
                {rows === null ? <p role="status">Loading benchmark results…</p> : rows.length === 0 ? (
                    <p role="status">No Calivene benchmark results are available on this site yet.</p>
                ) : (
                    <table>
                        <caption>Latest time for each test in microseconds</caption>
                        <thead>
                            <tr>
                                <th scope="col">Test</th>
                                {platforms.map(platform => (
                                    <th scope="col" key={platform}>{platform === 'Macos' ? 'macOS' : platform}</th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map(([name, values]) => (
                                <tr key={name}>
                                    <th scope="row">{name}</th>
                                    {platforms.map(platform => (
                                        <td key={platform}>{values.get(platform)?.toFixed(3) ?? 'No data'}</td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </main>
        </Layout>
    );
}