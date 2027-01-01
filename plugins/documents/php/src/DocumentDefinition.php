<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Closure;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Mail\Mailable;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use Spatie\LaravelPdf\PdfBuilder;

/**
 * How a document shows, and what the plugin does with its files.
 *
 * @template TModel of Model
 */
final class DocumentDefinition
{
    public private(set) ?string $pluralLabel = null;

    public private(set) ?string $emailLabel = null;

    public private(set) ?string $remakeLabel = null;

    public private(set) Icon|CustomIcon $icon = Icon::FileText;

    public private(set) string $view = '';

    /** @var (Closure(TModel, string): array<string, mixed>)|null */
    public private(set) ?Closure $data = null;

    /** @var (Closure(TModel, string): string)|null */
    public private(set) ?Closure $fileName = null;

    /** @var (Closure(PdfBuilder, TModel): mixed)|null */
    public private(set) ?Closure $pdf = null;

    /** @var (Closure(TModel): (string|null))|null */
    public private(set) ?Closure $locale = null;

    public private(set) ?string $keysLabel = null;

    /** @var (Closure(): array<string>)|null */
    public private(set) ?Closure $keys = null;

    public private(set) bool $isKept = false;

    public private(set) ?int $retention = null;

    /** @var (Closure(TModel): (string|null))|null */
    public private(set) ?Closure $recipient = null;

    /** @var (Closure(TModel, KeptDocument): Mailable)|null */
    public private(set) ?Closure $mail = null;

    public private(set) bool $isQueued = false;

    // Its name is looked up where the document sets no label alone, as the doctor lists each word without a translation.
    public string $label {
        get => $this->ownLabel ?? __($this->name);
    }

    private ?string $ownLabel = null;

    /** @internal */
    public function __construct(private readonly string $name) {}

    /** Names the document on its button and on the Documents page, such as "Invoice". */
    public function label(string $label): static
    {
        $this->ownLabel = $label;

        return $this;
    }

    /** Names the button that opens the documents of a selection, and the file that holds them, such as "Invoices". */
    public function pluralLabel(string $label): static
    {
        $this->pluralLabel = $label;

        return $this;
    }

    /** Names the button that emails the document, "Send by email" by default. */
    public function emailLabel(string $label): static
    {
        $this->emailLabel = $label;

        return $this;
    }

    /** Names the button that makes another version, "Make again" by default. */
    public function remakeLabel(string $label): static
    {
        $this->remakeLabel = $label;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): static
    {
        $this->icon = $icon;

        return $this;
    }

    /** The view of the application's that it prints, such as `documents.invoice`. Every document needs one. */
    public function view(string $name): static
    {
        $this->view = $name;

        return $this;
    }

    /**
     * What the view shows of a record, and of the key that the user chose, empty for a document without `keysUsing()`.
     *
     * @param  Closure(TModel, string): array<string, mixed>  $data
     */
    public function dataUsing(Closure $data): static
    {
        $this->data = $data;

        return $this;
    }

    /**
     * Names the file of a record and a key, without its extension, in place of the label and the record's key.
     *
     * @param  Closure(TModel, string): string  $name
     */
    public function fileNameUsing(Closure $name): static
    {
        $this->fileName = $name;

        return $this;
    }

    /**
     * Sets the paper, the margins, the header and the footer, and anything else of Spatie's builder:
     * `pdfUsing(fn (PdfBuilder $pdf) => $pdf->format(Format::A4)->footerView('documents.footer'))`.
     *
     * @param  Closure(PdfBuilder, TModel): mixed  $customize
     */
    public function pdfUsing(Closure $customize): static
    {
        $this->pdf = $customize;

        return $this;
    }

    /**
     * Writes the document, its file's name and its email in the record's language, such as the customer's, in place of the
     * user's. Null keeps the user's.
     *
     * @param  Closure(TModel): (string|null)  $locale
     */
    public function localeUsing(Closure $locale): static
    {
        $this->locale = $locale;

        return $this;
    }

    /**
     * Lets the user choose which document of the record to open, such as the month of a statement. The closure gives the
     * labels by their keys as the modal opens, and the first is chosen on one record. A key has at most 64 characters.
     *
     * @param  Closure(): array<string>  $keys
     */
    public function keysUsing(string $label, Closure $keys): static
    {
        $this->keysLabel = $label;
        $this->keys = $keys;

        return $this;
    }

    /**
     * Keeps the file that the first opening makes, and opens that file from then on, whatever changes in the record. Without
     * it, each opening makes the document from the record as it is.
     */
    public function kept(): static
    {
        $this->isKept = true;

        return $this;
    }

    /** Has `halogen:prune` delete the kept files older than this. They stay for good by default. */
    public function retention(int $days): static
    {
        $this->retention = $days > 0 ? $days : throw new InvalidArgumentException('A document is kept for a day at least.');

        return $this;
    }

    /**
     * The address of the record, which the email's dialog opens with. An email to a selection skips a record without one.
     *
     * @param  Closure(TModel): (string|null)  $recipient
     */
    public function recipientUsing(Closure $recipient): static
    {
        $this->recipient = $recipient;

        return $this;
    }

    /**
     * The application's own email, which attaches the kept file: `new InvoiceMail($order, $file)`, whose `attachments()`
     * gives `[$this->file]`.
     *
     * @param  Closure(TModel, KeptDocument): Mailable  $mail
     */
    public function mailUsing(Closure $mail): static
    {
        $this->mail = $mail;

        return $this;
    }

    /**
     * Runs what the user does with a selection on the queue, for one that takes longer than a request. The message under the
     * bell offers the file, so the panel needs its `databaseNotifications()`.
     */
    public function queued(): static
    {
        $this->isQueued = true;

        return $this;
    }

    /** @internal */
    public function firstKey(): string
    {
        return (string) array_key_first($this->keys === null ? [] : ($this->keys)());
    }
}
