<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Form\CustomField;
use Halogen\Table\CustomColumn;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The code of a record, for a form, a list, its page and its labels:
 *
 *     Barcode::make($product->barcode)->format(BarcodeFormat::Ean13)->input()->unique()
 */
final class Barcode
{
    /** @internal */
    public private(set) BarcodeFormat $format = BarcodeFormat::Code128;

    /** @internal */
    public private(set) bool $hasText = true;

    private ?string $label = null;

    /**
     * @param  Column<Model|Input, mixed>|null  $column
     * @param  Closure(Model): mixed  $code
     */
    private function __construct(private readonly ?Column $column, private readonly Closure $code) {}

    /** @param Column<Model|Input, mixed> $column */
    public static function make(Column $column): self
    {
        return new self($column, fn (Model $record): mixed => $record->getAttribute($column->name()));
    }

    /**
     * A code that no column holds, such as the address that a QR code opens.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): ?string  $code
     */
    public static function computed(Closure $code): self
    {
        /** @var Closure(Model): mixed $code */
        return new self(null, $code);
    }

    /** Code 128, unless set. */
    public function format(BarcodeFormat $format): self
    {
        $this->format = $format;

        return $this;
    }

    /** "Barcode", unless set. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** Leaves out the characters under the bars. */
    public function withoutText(): self
    {
        $this->hasText = false;

        return $this;
    }

    /** A text input that checks the code against its format. The Enter of a hand scanner goes on to the next input. */
    public function input(): CustomField
    {
        $column = $this->column ?? throw new LogicException('Barcode::input(): no column holds a computed code. Declare the barcode with `make()`.');

        return CustomField::make($column, Barcodes::INPUT)
            ->label($this->shownLabel())
            ->props(['format' => $this->format->value, 'camera' => app(Barcodes::class)->cameraWords()])
            ->rules([new ValidBarcode($this->format)]);
    }

    /** The code as a picture. */
    public function column(string $name): CustomColumn
    {
        return CustomColumn::computed($name, Barcodes::IMAGE, $this->codeOf(...))->label($this->shownLabel())->props($this->drawing());
    }

    /** The code as a picture. */
    public function entry(string $name): CustomEntry
    {
        return CustomEntry::computed($name, Barcodes::IMAGE, $this->codeOf(...))->label($this->shownLabel())->props($this->drawing());
    }

    /** @internal */
    public function codeOf(Model $record): ?string
    {
        $code = ($this->code)($record);

        return is_scalar($code) && (string) $code !== '' ? (string) $code : null;
    }

    /** @return array{format: string, hasText: bool} */
    private function drawing(): array
    {
        return ['format' => $this->format->value, 'hasText' => $this->hasText];
    }

    private function shownLabel(): string
    {
        return $this->label ?? __('Barcode');
    }
}
