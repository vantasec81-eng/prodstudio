import { Settings } from "lucide-react";
import { EmptyState } from "@/components/feedback/states";
import { Page } from "@/components/layout/page";

export function SettingsPage() {
  return (
    <Page title="Paramètres" description="Réglages de l'application.">
      <EmptyState
        icon={Settings}
        title="Aucun réglage pour l'instant"
        description="Les réglages apparaîtront avec les fonctions qu'ils contrôlent."
      />
    </Page>
  );
}
