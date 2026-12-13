/**
 * CSV for spreadsheets. Text that starts with = + - @ or a tab could run as
 * a formula when the file is opened, so it is prefixed with ' (numbers are
 * left as they are).
 */
export function toCsv(columns, rows) {
  const cell = (value) => {
    if (value === null || value === undefined) return "";
    if (typeof value === "number") return String(value);
    let textValue = String(value);
    if (/^[=+\-@\t\r]/.test(textValue)) textValue = `'${textValue}`;
    return /[",\r\n]/.test(textValue) ? `"${textValue.replace(/"/g, '""')}"` : textValue;
  };
  const lines = [columns.map(([title]) => cell(title)).join(",")];
  for (const row of rows) lines.push(columns.map(([, pick]) => cell(pick(row))).join(","));
  return `${lines.join("\r\n")}\r\n`;
}

/** Paise as rupees with two decimals, e.g. 50000 → "500.00". */
export function rupees(paise) {
  return paise === null || paise === undefined ? "" : (paise / 100).toFixed(2);
}
