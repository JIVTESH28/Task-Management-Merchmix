import styles from "./reports.module.css";

interface DataTableProps { caption: string; head: string[]; rows: (string | number)[][] }

/** Shows chart numbers as a plain table. The first cell of each row is its heading. */
export function DataTable({ caption, head, rows }: DataTableProps) {
  return (
    <table className={styles.dataTable}>
      <caption className={styles.hidden}>{caption}</caption>
      <thead><tr>{head.map((name) => <th key={name} scope="col">{name}</th>)}</tr></thead>
      <tbody>
        {rows.map(([name, ...values], row) => (
          <tr key={`${name} ${row}`}>
            <th scope="row">{name}</th>
            {values.map((value, index) => <td key={head[index + 1]}>{value}</td>)}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
