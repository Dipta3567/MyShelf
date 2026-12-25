import { create } from 'zustand';

interface Question {
  name: string;
  /** The last password was not right. */
  wrong: boolean;
  answer: (password: string | null) => void;
}

export const usePdfPassword = create<{ question: Question | null }>(() => ({ question: null }));

/** Asks for the password of a PDF. `null` means "Cancel". Passwords are never saved to disk. */
export const askPdfPassword = (name: string, wrong: boolean): Promise<string | null> =>
  new Promise((resolve) => {
    // A second question replaces the first, which then counts as cancelled.
    usePdfPassword.getState().question?.answer(null);
    const answer = (password: string | null) => {
      if (usePdfPassword.getState().question?.answer === answer) {
        usePdfPassword.setState({ question: null });
      }
      resolve(password);
    };
    usePdfPassword.setState({ question: { name, wrong, answer } });
  });
