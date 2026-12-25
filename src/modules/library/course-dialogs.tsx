import { useState, type FormEvent, type ReactNode } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import type { AppError, Course } from "@/types/app";

/** Création et modification d'un cours. L'erreur reste affichée et la saisie est conservée. */
export function CourseFormDialog(props: {
  trigger: ReactNode;
  heading: string;
  submitLabel: string;
  course?: Course;
  onSubmit: (title: string, description: string) => Promise<unknown>;
}) {
  const [open, setOpen] = useState(false);
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [error, setError] = useState<string>();
  const [busy, setBusy] = useState(false);

  function changeOpen(next: boolean) {
    if (next) {
      setTitle(props.course?.title ?? "");
      setDescription(props.course?.description ?? "");
      setError(undefined);
    }
    setOpen(next);
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    try {
      await props.onSubmit(title, description);
      setOpen(false);
    } catch (reason) {
      setError((reason as AppError).message);
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={changeOpen}>
      <DialogTrigger asChild>{props.trigger}</DialogTrigger>
      <DialogContent>
        <form onSubmit={submit} className="space-y-4">
          <DialogHeader>
            <DialogTitle>{props.heading}</DialogTitle>
            <DialogDescription>Le nom est obligatoire.</DialogDescription>
          </DialogHeader>
          <label className="block space-y-1 text-sm">
            <span>Nom du cours</span>
            <Input
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              maxLength={120}
              required
            />
          </label>
          <label className="block space-y-1 text-sm">
            <span>Description</span>
            <Input value={description} onChange={(e) => setDescription(e.target.value)} />
          </label>
          {error && (
            <p role="alert" className="text-destructive text-sm">
              {error}
            </p>
          )}
          <DialogFooter>
            <Button type="submit" disabled={busy || !title.trim()}>
              {props.submitLabel}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

export function PlayerDialog(props: { trigger: ReactNode; title: string; path: string }) {
  const [failed, setFailed] = useState(false);
  return (
    <Dialog onOpenChange={() => setFailed(false)}>
      <DialogTrigger asChild>{props.trigger}</DialogTrigger>
      <DialogContent className="sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{props.title}</DialogTitle>
          <DialogDescription>Lecture du fichier local.</DialogDescription>
        </DialogHeader>
        <video
          src={convertFileSrc(props.path)}
          controls
          autoPlay
          onError={() => setFailed(true)}
          className="aspect-video w-full rounded-md"
        />
        {failed && (
          <p role="alert" className="text-destructive text-sm">
            Lecture impossible. Ouvrez le dossier du cours pour vérifier le fichier.
          </p>
        )}
      </DialogContent>
    </Dialog>
  );
}
