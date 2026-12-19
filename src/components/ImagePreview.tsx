import { useEffect, useState } from "react";
import {
  Dialog,
  DialogContent,
  DialogTitle,
} from "@/components/ui/dialog";
import { getImageBase64 } from "@/lib/tauri";
import { useTranslation } from "@/i18n";
import { Loader2 } from "lucide-react";

interface ImagePreviewProps {
  id: number | null;
  open: boolean;
  onClose: () => void;
}

export function ImagePreview({ id, open, onClose }: ImagePreviewProps) {
  const { t } = useTranslation();
  const [src, setSrc] = useState<string | null>(null);

  useEffect(() => {
    if (id === null) { setSrc(null); return; }
    getImageBase64(id).then(setSrc).catch(() => setSrc(null));
  }, [id]);

  if (id === null) return null;

  return (
    <Dialog open={open} onOpenChange={(v) => !v && onClose()}>
      <DialogContent className="max-w-3xl">
        <DialogTitle className="sr-only">{t("image_preview")}</DialogTitle>
        {src ? (
          <img
            src={src}
            alt="preview"
            className="max-h-[70vh] w-full object-contain rounded"
          />
        ) : (
          <div className="flex h-48 items-center justify-center">
            <Loader2 className="size-6 animate-spin text-muted-foreground" />
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
