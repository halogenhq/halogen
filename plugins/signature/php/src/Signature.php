<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Closure;
use Halogen\Action\Input;
use Halogen\CurrentPanel;
use Halogen\Eloquent\Column;
use Halogen\Entries\CustomEntry;
use Halogen\Events\Origin;
use Halogen\Files\NamedImage;
use Halogen\Form\CustomField;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\Upload;
use Halogen\Schema\ActivityOriginKind;
use Halogen\Table\ImageColumn;
use Halogen\Table\TernaryFilter;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\JsonSchema\Types\Type;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;
use LogicException;
use Throwable;

/**
 * A signature of a model's records, for a field, an action's modal, an entry, a column and a filter:
 *
 *     Signature::make('receipt')->label('Received by')->statement('I received the parcels in good order.')
 *
 * Nobody changes a saved signature, and nobody clears it but those whom `clearableFor()` names.
 *
 * @extends RelatedValue<Model, array<string, mixed>>
 */
final class Signature extends RelatedValue
{
    private const int LINK_MINUTES = 30;

    private const int MAX_KILOBYTES = 512;

    private ?string $label = null;

    private ?string $statement = null;

    private ?string $clearableFor = null;

    /** @var class-string<Model>|null The model that the field is of. */
    private ?string $model = null;

    private function __construct(private readonly string $name) {}

    /** @param string $name Tells the signature from the record's others, and is the name of its column, its entry and its filter. */
    public static function make(string $name): self
    {
        return new self($name);
    }

    /** What the field, the column, the entry and the filter are called, such as "Received by". */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** What the signer agrees to. Each signature keeps the words that its signer read. */
    public function statement(string $statement): self
    {
        $this->statement = $statement;

        return $this;
    }

    /** Lets those who have the ability over the record clear a saved signature in the field, and sign again. Nobody may by default. */
    public function clearableFor(string $ability): self
    {
        $this->clearableFor = $ability;

        return $this;
    }

    /**
     * The field that signs the record.
     *
     * @param  Column<Model, mixed>  $column  An `input()`, since no column of the record holds the signature.
     */
    public function field(Column $column): CustomField
    {
        $this->model = $column->model();

        return $this->pad(CustomField::related($column, $this, Signatures::PAD));
    }

    /**
     * The input of an action's modal, which its `Input` holds as a `NewSignature` and its handler gives to `sign()`. Name it as
     * the signature.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function input(Column $column): CustomField
    {
        return $this->pad(CustomField::make($column, Signatures::PAD))->rules([
            function (string $attribute, mixed $value, Closure $fail): void {
                $problem = NewSignature::problem(is_array($value) ? $value : []);
                if ($problem !== null) {
                    $fail($problem);
                }
            },
        ]);
    }

    /** Who signed, when and on what, with the picture. Give it the field's `visibleFor()`. */
    public function entry(): CustomEntry
    {
        $entry = CustomEntry::loaded($this->name, Signatures::ENTRY, $this->load(...))->props([
            ...self::reader(),
            'labels' => self::entryLabels(),
        ]);

        return $this->label === null ? $entry : $entry->label($this->label);
    }

    /** The picture, which the signer's name describes. Give it the field's `visibleFor()`. */
    public function column(): ImageColumn
    {
        $column = ImageColumn::loaded($this->name, fn (Collection $records): array => array_map(
            fn (Signed $signed): array => [new NamedImage($signed->signer, self::link($signed))],
            $this->held($records),
        ));

        return $this->label === null ? $column : $column->label($this->label);
    }

    /** Keeps the signed records, or those that nobody signed. Whoever sees the table may use it, so leave it out of one that some users read without the field. */
    public function filter(): TernaryFilter
    {
        $filter = TernaryFilter::query($this->name)->trueLabel(trans()->string('Signed'))->falseLabel(trans()->string('Not signed'))
            ->queryUsing(function (Builder $query, bool $isSigned): void {
                $signed = Signed::query()->select('record_id')->where('record_type', $query->getModel()->getMorphClass())->where('name', $this->name);
                $query->whereIn($query->getModel()->getQualifiedKeyName(), $signed, 'and', ! $isSigned);
            });

        return $this->label === null ? $filter : $filter->label($this->label);
    }

    /**
     * Signs the record with the input of the running action's modal. The action's own ability says who may.
     *
     * @throws ValidationException Where the record is signed already.
     */
    public function sign(Model $record, NewSignature $signature): Signed
    {
        if ($this->isSigned($record)) {
            throw ValidationException::withMessages([$this->name => trans()->string('The record is already signed.')]);
        }

        return $this->store($record, $signature, Upload::take($signature->upload), $this->name, (new Signed)->getConnection()->afterRollBack(...));
    }

    /** The record's signature, or null where nobody signed. */
    public function find(Model $record): ?Signed
    {
        return Signed::of($record)->where('name', $this->name)->first();
    }

    public function isSigned(Model $record): bool
    {
        return Signed::of($record)->where('name', $this->name)->exists();
    }

    /** Deletes the record's signature and its picture, whoever asks. */
    public function clear(Model $record): void
    {
        $this->find($record)?->delete();
    }

    /** @internal */
    public function cast(): string
    {
        return 'array';
    }

    /** @internal */
    public function load(Collection $records): iterable
    {
        $isPanel = self::isPanel();
        $owners = $records->keyBy(fn (Model $record): string => (string) $record->getKey());
        $values = [];
        foreach ($this->held($records) as $key => $signed) {
            $values[$key] = [
                'id' => $signed->id,
                'signer' => $signed->signer,
                'method' => $signed->method->value,
                ...($signed->statement === null ? [] : ['statement' => $signed->statement]),
                'signedAt' => $signed->signed_at->toIso8601ZuluString(),
                ...($isPanel ? ['url' => self::link($signed), 'clearable' => $this->mayClear($owners[(string) $key])] : []),
            ];
        }

        return $values;
    }

    /** @internal */
    public function check(?Model $record, mixed $value, Check $check): void
    {
        $value = self::given($value);
        $problem = $this->refusal($record, $record === null ? null : $this->find($record), $value);
        if ($problem === null && is_string($value['upload'] ?? null) && $check->upload($value['upload']) === null) {
            $problem = trans()->string('The signature\'s upload is gone. Sign again.');
        }
        if ($problem !== null) {
            throw ValidationException::withMessages([$check->field => $problem]);
        }
    }

    /** @internal */
    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $value = self::given($value);
        // Another request may have signed or cleared since the check.
        $held = Signed::of($record)->where('name', $this->name)->lockForUpdate()->first();
        $problem = $this->refusal($record, $held, $value);
        if ($problem !== null) {
            throw ValidationException::withMessages([$save->field => $problem]);
        }
        if (isset($value['id']) || $value === [] && $held === null) {
            return null;
        }
        $held?->delete();
        $new = $value === [] ? null : NewSignature::from($value);
        $signed = $new === null ? null : $this->store($record, $new, $save->upload($new->upload), $save->field, $save->onRollback(...));

        return new Change($held?->signer, $signed?->signer);
    }

    /** @internal Neither a link, which each read signs again, nor who reads it is a change. */
    public function version(mixed $value): mixed
    {
        $value = self::given($value);

        return isset($value['id']) ? Arr::only($value, ['id', 'signer']) : $value;
    }

    /** @internal */
    public function schema(JsonSchema $schema): Type
    {
        return $schema->object([
            'id' => $schema->integer(),
            'signer' => $schema->string()->description('The name of the person who signed.'),
            'method' => $schema->string()->enum(array_column(SigningMethod::cases(), 'value')),
            'statement' => $schema->string()->description('What the signer agreed to.'),
            'signedAt' => $schema->string()->format('date-time'),
        ])->description('The record\'s signature. Only a form of the panel signs a record or clears its signature, so send it back as it is, or leave it out.');
    }

    /** @internal */
    public function abilities(): array
    {
        return $this->clearableFor === null || $this->model === null ? [] : [[$this->clearableFor, $this->model]];
    }

    private function pad(CustomField $field): CustomField
    {
        $field->props([
            'statement' => $this->statement,
            ...self::reader(),
            'labels' => [
                ...self::entryLabels(),
                'signer' => __('Signer\'s name'),
                'canvas' => __('Sign here'),
                'undo' => __('Undo'),
                'clear' => __('Clear'),
                'useName' => __('Use the name as the signature'),
                'accept' => __('Accept'),
                'accepted' => __('Accepted. It\'s stored with the form.'),
                'signAgain' => __('Sign again'),
                'remove' => __('Clear the signature'),
                'removed' => __('Saving the form clears the signature.'),
                'keep' => __('Keep the signature'),
                'needName' => __('Type the signer\'s name first.'),
                'needSignature' => __('Sign in the box first, or use the name as the signature.'),
                'nameUsed' => __('The name is the signature.'),
                'undone' => __('The last stroke is gone.'),
                'cleared' => __('The box is empty.'),
                'uploading' => __('Uploading the signature'),
                'failed' => __('The signature couldn\'t be uploaded.'),
            ],
        ])->uploads(FileRules::make()->image()->acceptedFileTypes('image/png')->maxSize(self::MAX_KILOBYTES));

        return $this->label === null ? $field : $field->label($this->label);
    }

    /** @return array<string, mixed> */
    private static function entryLabels(): array
    {
        return [
            'none' => __('Not signed'),
            'picture' => __('Signature of :name'),
            'signed' => __('Signed on :date'),
            'signedTyped' => __('Signed with a typed name on :date'),
        ];
    }

    /** @return array{locale: string, timeZone: string} */
    private static function reader(): array
    {
        return ['locale' => FormattingLocale::current(), 'timeZone' => Timezone::current()];
    }

    private static function link(Signed $signed): string
    {
        return Storage::disk($signed->disk)->temporaryUrl($signed->path, now()->addMinutes(self::LINK_MINUTES));
    }

    /**
     * The signature of each record, by the record's key.
     *
     * @param  Collection<int, *>  $records
     * @return array<array-key, Signed>
     */
    private function held(Collection $records): array
    {
        $first = $records->first();
        if ($first === null) {
            return [];
        }

        return Signed::query()->where('record_type', $first->getMorphClass())->whereIn('record_id', $records->modelKeys())
            ->where('name', $this->name)->get()->keyBy(fn (Signed $signed): int|string => $signed->record_id)->all();
    }

    private function mayClear(Model $record): bool
    {
        return $this->clearableFor !== null && CurrentPanel::allows($this->clearableFor, $record);
    }

    /** Whether the request comes from the panel's own pages, where a user may act as another. */
    private static function isPanel(): bool
    {
        return in_array(Origin::current()?->kind, [null, ActivityOriginKind::Impersonation], true);
    }

    /**
     * Why the save can't leave the record with the value.
     *
     * @param  array<string, mixed>  $value
     */
    private function refusal(?Model $record, ?Signed $held, array $value): ?string
    {
        if ($value === [] && $held === null) {
            return null;
        }
        if ($held !== null && ($value['id'] ?? null) === $held->id) {
            return ($value['signer'] ?? $held->signer) === $held->signer && ! isset($value['upload']) ? null : trans()->string('The record is already signed.');
        }

        return match (true) {
            ! self::isPanel() => trans()->string('Only a form of the panel signs a record or clears its signature.'),
            $held !== null && ($record === null || ! $this->mayClear($record)) => $value === []
                ? trans()->string('You may not clear this signature.')
                : trans()->string('The record is already signed.'),
            $value === [] => null,
            isset($value['id']) => trans()->string('The signature isn\'t the one that the record holds.'),
            default => NewSignature::problem($value),
        };
    }

    /** @return array<string, mixed> */
    private static function given(mixed $value): array
    {
        /** @var array<string, mixed> */
        return is_array($value) ? $value : [];
    }

    /** @param Closure(Closure(): mixed): void $onRollback */
    private function store(Model $record, NewSignature $signature, Upload $upload, string $field, Closure $onRollback): Signed
    {
        if (! $record->exists) {
            throw new LogicException('Save the record before it is signed.');
        }
        $pictures = app(Pictures::class);
        $disk = $pictures->disk();
        $path = $pictures->store($upload->file());
        $signed = new Signed([
            'record_type' => $record->getMorphClass(),
            'record_id' => $record->getKey(),
            'name' => $this->name,
            'signer' => trim($signature->signer),
            'method' => $signature->method,
            'statement' => $this->statement,
            'disk' => $disk,
            'path' => $path,
            'collected_by' => Origin::current()->impersonator ?? Auth::id(),
            'signed_at' => now(),
        ]);
        try {
            // In a transaction of its own, which an engine takes back alone.
            $signed->getConnection()->transaction(fn (): bool => $signed->save());
        } catch (Throwable $failure) {
            Storage::disk($disk)->delete($path);

            throw $failure instanceof UniqueConstraintViolationException
                ? ValidationException::withMessages([$field => trans()->string('The record is already signed.')])
                : $failure;
        }
        $onRollback(fn (): bool => Storage::disk($disk)->delete($path));

        return $signed;
    }
}
