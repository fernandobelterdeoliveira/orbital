import { type FormEvent, useEffect, useState } from "react";

type Distribution = {
  count: number;
  min: number | null;
  max: number | null;
  mean: number | null;
  median: number | null;
  population_variance: number | null;
  population_std_dev: number | null;
  p05: number | null;
  p95: number | null;
};

type Report = {
  start_date: string;
  end_date: string;
  asteroid_count: number;
  potentially_hazardous_asteroid_count: number;
  approach_count: number;
  diameter_m: Distribution;
  velocity_kmh: Distribution;
  miss_distance_km: Distribution;
  velocity_distance_pearson_r: number | null;
  diameter_histogram: Array<{ min_m: number; max_m_exclusive: number | null; count: number }>;
  daily_approaches: Array<{ date: string; approaches: number; potentially_hazardous_approaches: number }>;
};

const number = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 4 });
const day = new Intl.DateTimeFormat("pt-BR", { day: "2-digit", month: "short", timeZone: "UTC" });
const fields = [
  ["count", "Observações"],
  ["min", "Mínimo"],
  ["max", "Máximo"],
  ["mean", "Média"],
  ["median", "Mediana"],
  ["population_variance", "Variância populacional"],
  ["population_std_dev", "Desvio padrão"],
  ["p05", "Percentil 5"],
  ["p95", "Percentil 95"],
] as const;

function display(value: number | null) {
  return value === null ? "—" : number.format(value);
}

function dateLabel(value: string) {
  return day.format(new Date(value + "T00:00:00Z"));
}

function utcDate(daysAgo: number) {
  const current = new Date();
  current.setUTCDate(current.getUTCDate() - daysAgo);
  return current.toISOString().slice(0, 10);
}

function Bars({ rows, hazard = false }: {
  rows: Array<{ label: string; count: number; hazardous?: number }>;
  hazard?: boolean;
}) {
  const maximum = rows.reduce((max, row) => Math.max(max, row.count), 1);
  return (
    <>
      {hazard && <p className="legend"><span /> Potencialmente perigosas</p>}
      <ul className="bars">
        {rows.map(({ label, count, hazardous = 0 }) => (
          <li key={label}>
            <span>{label}</span>
            <span className="bar-track" aria-hidden="true">
              <span className="bar-total" style={{ width: (count / maximum) * 100 + "%" }}>
                <span className="bar-hazard" style={{ width: (count ? hazardous / count : 0) * 100 + "%" }} />
              </span>
            </span>
            <strong>{display(count)}</strong>
            {hazard && <span className="sr-only">, {hazardous} potencialmente perigosas</span>}
          </li>
        ))}
      </ul>
    </>
  );
}

export function App() {
  const [start, setStart] = useState(() => utcDate(6));
  const [end, setEnd] = useState(() => utcDate(0));
  const [request, setRequest] = useState(() => ({ start, end }));
  const [report, setReport] = useState<Report | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    const controller = new AbortController();
    const params = new URLSearchParams({ start_date: request.start, end_date: request.end });
    setLoading(true);
    setReport(null);
    setError("");
    fetch("/api/v1/asteroids/analytics?" + params, { signal: controller.signal })
      .then(async (response) => {
        if (!response.ok) throw new Error("Falha ao consultar a API (HTTP " + response.status + ").");
        return response.json() as Promise<Report>;
      })
      .then((data) => { if (!controller.signal.aborted) setReport(data); })
      .catch((reason: unknown) => {
        if (!controller.signal.aborted) {
          setError(reason instanceof Error ? reason.message : "Não foi possível carregar os dados.");
        }
      })
      .finally(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, [request]);

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setRequest({ start, end });
  }

  return (
    <>
      <header className="top"><div className="top-inner"><strong>ORBITAL</strong><span>Asteroid Tracker</span></div></header>
      <main>
        <div className="intro">
          <div>
            <h1>Análise de asteroides</h1>
            <p>Dados da NASA NeoWs armazenados pelo Orbital.</p>
          </div>
          <form onSubmit={submit}>
            <label>Início (UTC)<input type="date" required value={start} max={end} onChange={(event) => setStart(event.target.value)} /></label>
            <label>Fim (UTC)<input type="date" required value={end} min={start} onChange={(event) => setEnd(event.target.value)} /></label>
            <button type="submit" disabled={loading}>Consultar</button>
          </form>
        </div>
        {loading && <p role="status" className="message">Carregando dados do período…</p>}
        {error && <p role="alert" className="message error">{error}</p>}
        {report && (
          <div className="report">
            <section className="metrics" aria-label="Indicadores do período">
              <div><span>Asteroides</span><strong>{display(report.asteroid_count)}</strong></div>
              <div><span>Potencialmente perigosos</span><strong>{display(report.potentially_hazardous_asteroid_count)}</strong></div>
              <div><span>Aproximações</span><strong>{display(report.approach_count)}</strong></div>
              <div><span>Pearson · velocidade × distância</span><strong>{display(report.velocity_distance_pearson_r)}</strong></div>
            </section>
            {report.approach_count === 0 ? (
              <p className="message">Nenhuma aproximação armazenada neste período. A cobertura da coleta ainda é desconhecida.</p>
            ) : (
              <>
                <div className="charts">
                  <section className="panel">
                    <h2>Aproximações por dia</h2>
                    <Bars hazard rows={report.daily_approaches.map((row) => ({
                      label: dateLabel(row.date) + " " + row.date.slice(0, 4),
                      count: row.approaches,
                      hazardous: row.potentially_hazardous_approaches,
                    }))} />
                  </section>
                  <section className="panel">
                    <h2>Distribuição por diâmetro</h2>
                    <Bars rows={report.diameter_histogram.map((bin) => ({
                      label: bin.max_m_exclusive === null
                        ? "≥ " + display(bin.min_m) + " m"
                        : display(bin.min_m) + "–<" + display(bin.max_m_exclusive) + " m",
                      count: bin.count,
                    }))} />
                  </section>
                </div>
                <section className="panel">
                  <h2>Estatísticas descritivas</h2>
                  <div className="table-scroll">
                    <table>
                      <thead><tr><th scope="col">Medida</th><th scope="col">Diâmetro (m)</th><th scope="col">Velocidade (km/h)</th><th scope="col">Distância (km)</th></tr></thead>
                      <tbody>{fields.map(([key, label]) => (
                        <tr key={key}>
                          <th scope="row">{label}</th>
                          <td>{display(report.diameter_m[key])}</td>
                          <td>{display(report.velocity_kmh[key])}</td>
                          <td>{display(report.miss_distance_km[key])}</td>
                        </tr>
                      ))}</tbody>
                    </table>
                  </div>
                  <p className="note">Valores exibidos com até quatro casas decimais. A variância usa a unidade ao quadrado.</p>
                </section>
              </>
            )}
          </div>
        )}
      </main>
    </>
  );
}
