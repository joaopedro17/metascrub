import type { Labels, Options, Output, Settings } from "../api";
import { Dialog } from "./Dialog";

interface Props {
  open: boolean;
  onClose: () => void;
  settings: Settings;
  onChange: (settings: Settings) => void;
  onChooseFolder: () => void;
  labels: Labels;
}

type Flag = Exclude<keyof Options, "trackedChanges">;

export function OptionsPanel({ open, onClose, settings, onChange, onChooseFolder, labels }: Props) {
  const setOutput = (output: Output) => onChange({ ...settings, output });
  const setFlag = (flag: Flag, value: boolean) =>
    onChange({ ...settings, options: { ...settings.options, [flag]: value } });

  const check = (flag: Flag, label: string, note?: string) => (
    <label className="check">
      <input type="checkbox" checked={settings.options[flag]} onChange={(e) => setFlag(flag, e.target.checked)} />
      <span>
        {labels[label]}
        {note && <small>{labels[note]}</small>}
      </span>
    </label>
  );

  const kind = settings.output.kind;
  return (
    <Dialog open={open} onClose={onClose} title={labels["app-options"] ?? ""} closeLabel={labels["app-close"]} className="panel">
      <fieldset>
        <legend>{labels["app-save-heading"]}</legend>
        <label className="check">
          <input type="radio" name="output" checked={kind === "nextToOriginal"} onChange={() => setOutput({ kind: "nextToOriginal" })} />
          <span>{labels["app-save-next"]}</span>
        </label>
        <label className="check">
          <input
            type="radio"
            name="output"
            checked={kind === "folder"}
            onChange={() => (settings.output.kind === "folder" ? undefined : onChooseFolder())}
          />
          <span>
            {labels["app-save-folder"]}
            <small>{settings.output.kind === "folder" ? settings.output.path : labels["app-save-folder-none"]}</small>
          </span>
        </label>
        {kind === "folder" && (
          <button type="button" className="indent" onClick={onChooseFolder}>
            {labels["app-save-folder-choose"]}
          </button>
        )}
        <label className="check">
          <input type="radio" name="output" checked={kind === "inPlace"} onChange={() => setOutput({ kind: "inPlace" })} />
          <span>
            {labels["app-save-in-place"]}
            <small>{labels["app-save-in-place-note"]}</small>
          </span>
        </label>
      </fieldset>
      <fieldset>
        <legend>{labels["app-keep-heading"]}</legend>
        {check("keepFileTimes", "app-keep-file-times")}
        {check("keepComments", "app-keep-comments")}
        {check("keepAttachments", "app-keep-attachments")}
        {check("keepBookInfo", "app-keep-book-info")}
        {check("keepLocation", "app-keep-location")}
        {check("keepColorProfile", "app-keep-color-profile")}
        {check("stripOrientation", "app-strip-orientation")}
      </fieldset>
      <fieldset>
        <legend>{labels["app-more-heading"]}</legend>
        {check("removeJunk", "app-remove-junk", "app-remove-junk-note")}
        {check("rename", "app-rename")}
        {check("showValues", "app-show-values")}
        {check("checksums", "app-checksums")}
      </fieldset>
    </Dialog>
  );
}
