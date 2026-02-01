const ICONS = { bus: "bus", tram: "train-tram", rail: "train" };

// From mustache.js
var entityMap = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
  "/": "&#x2F;",
  "`": "&#x60;",
  "=": "&#x3D;",
};

function escapeHtml(string) {
  return String(string).replace(/[&<>"'`=\/]/g, function (s) {
    return entityMap[s];
  });
}

function renderDeparture(dep, isFirst) {
  if (dep.is_empty) {
    return '<span class="delay"></span><span class="time">-</span>';
  }

  const delayText =
    dep.delay_mins > 0
      ? `+${dep.delay_mins}`
      : dep.delay_mins < 0
        ? dep.delay_mins
        : "";

  const timeClass = isFirst
    ? dep.delay_mins === 0
      ? "on-time"
      : "delayed"
    : "";

  const unit = dep.is_absolute_time ? "" : '<span class="time-unit">min</span>';

  return `
    <span class="delay">${delayText}</span>
    <span class="time ${timeClass}">${dep.time_display}${unit}</span>
  `;
}

function renderRow(row, numDepartures) {
  const icon = ICONS[row.vehicle_type] || "circle-question";
  const vehicleType = ICONS[row.vehicle_type] ? row.vehicle_type : "unknown";

  const departures = Array.from(
    { length: numDepartures },
    (_, i) => row.departures[i] ?? { is_empty: true },
  )
    .map(
      (dep, i) =>
        `<td><div class="departure">${renderDeparture(dep, i === 0)}</div></td>`,
    )
    .join("");

  return `
    <tr class="vehicle-${vehicleType}">
      <td><div class="icon"><i class="fa-solid fa-${icon}"></i></div></td>
      <td><span class="line">${escapeHtml(row.line)}</span></td>
      <td class="destination">${escapeHtml(row.destination)}</td>
      ${departures}
    </tr>
  `;
}

const eventSource = new EventSource("/sse/departures");

eventSource.onmessage = (event) => {
  const data = JSON.parse(event.data);

  document.querySelector(".station-name").textContent = data.station;
  document.querySelector(".update-time").textContent =
    `Updated: ${data.updated}`;
  document.querySelector("tbody").innerHTML = data.rows
    .map((row) => renderRow(row, data.num_departures))
    .join("");
};

eventSource.onerror = () => {
  document.querySelector(".update-time").textContent =
    `SSE connection lost, trying to reconnect...`;
};
