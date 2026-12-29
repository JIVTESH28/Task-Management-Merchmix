import styles from "./LoginPage.module.css";

const TEST_ACCOUNTS = [
  { name: "Admin", note: "Creates and assigns tasks", email: "admin@example.com", password: "Admin@12345" },
  { name: "James Bond", note: "Staff, sees assigned tasks", email: "jamesbond@example.com", password: "Bond@12345" },
];

/** Buttons that fill in one of the seeded accounts from `.env.example`. For development builds only. */
export function TestAccounts({ onPick }: { onPick: (account: { email: string; password: string }) => void }) {
  return (
    <div className={styles.accounts}>
      <p className={styles.mute}>Test accounts, shown in local development only</p>
      {TEST_ACCOUNTS.map((account) => (
        <button key={account.email} type="button" onClick={() => onPick(account)}>
          <span>{account.name}<small>{account.note}</small></span>
          <span className={styles.mute}>Use</span>
        </button>
      ))}
    </div>
  );
}
