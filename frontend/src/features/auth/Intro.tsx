import { Icon } from "@/components/ui";
import { Logo } from "@/components/Logo";
import styles from "./LoginPage.module.css";

const POINTS = [
  ["Admins plan the work", "Create tasks, set a priority and assign them."],
  ["Staff see only their own tasks", "A short, private list with nothing extra in it."],
  ["Everyone stays up to date", "A notification appears when a task is assigned."],
];

/** The dark half of the sign-in page that says what the app does. */
export function Intro() {
  return (
    <section className={styles.intro}>
      <Logo inverted />
      <div>
        <h2>Know who is doing what.</h2>
        <p>Taskboard keeps your team’s tasks in one place, from first idea to done.</p>
        <ul>
          {POINTS.map(([title, text]) => (
            <li key={title}>
              <Icon name="check" />
              <div><strong>{title}</strong><span>{text}</span></div>
            </li>
          ))}
        </ul>
      </div>
      <p className={styles.small}>Access is by invitation. Your admin sets up your account.</p>
    </section>
  );
}
