'use client';

import { ReactNode } from 'react';

// MyShelf has no accounts. Readest's shared components still ask who is signed
// in before they touch its cloud, so this always answers "nobody".
export interface AppUser {
  id: string;
}

interface AuthContextType {
  token: string | null;
  user: AppUser | null;
}

const NOBODY: AuthContextType = { token: null, user: null };

export const AuthProvider = ({ children }: { children: ReactNode }) => <>{children}</>;

export const useAuth = (): AuthContextType => NOBODY;
