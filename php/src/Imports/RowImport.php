<?php

declare(strict_types=1);

namespace Halogen\Imports;

use BackedEnum;
use Halogen\Action\Input;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\KeyValue;
use Halogen\Http\Catalog;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\ImportsValue;
use Halogen\Resource;
use Halogen\Support\ListCell;
use Halogen\Transfers\TransferOptions;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Cache\LockProvider;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Database\DeadlockException;
use Illuminate\Database\DetectsConcurrencyErrors;
use Illuminate\Database\DetectsLostConnections;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Validation\ValidationException;
use PDOException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * Writes one row as the resource's form writes what a browser sends, and asks the same policy.
 *
 * @internal
 */
final readonly class RowImport
{
    use DetectsConcurrencyErrors, DetectsLostConnections;

    // Of a row that finds and writes its record.
    private const int LOCK_SECONDS = 60;

    public function __construct(
        private Imports $imports,
        private RecordForm $form,
        private RecordWriter $writer,
        private ResourceAccess $access,
        private RelatedRecords $related,
        private ImportReceipts $receipts,
        private Repository $cache,
    ) {}

    /**
     * Null once the record is written, or why it isn't. What another try may write throws, for the queue.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $cells
     */
    public function write(Resource $resource, Importer $importer, ImportRun $run, int $line, array $cells): ?string
    {
        $sensitive = new SensitiveTexts;
        $reason = $this->attempt($resource, $importer, $run, $line, $cells, $sensitive);

        return $reason === null ? null : $sensitive->conceal($reason);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $cells
     */
    private function attempt(Resource $resource, Importer $importer, ImportRun $run, int $line, array $cells, SensitiveTexts $sensitive): ?string
    {
        $options = TransferOptions::input($importer->options, $run->options);
        try {
            $values = $this->values($resource, $importer, $run, $cells, $options, $sensitive);
            $name = $importer->resolve?->name();
            $held = $name === null ? null : $this->held($resource, $name, $values);
            if ($name === null || $held === null) {
                $this->save($resource, $importer, $run, $line, null, $values, $options);

                return null;
            }
            // Of two rows of one record, in jobs that run at once, the second finds what the first created.
            $this->alone([$run->origin->panel, $run->origin->tenant, $run->resource, $run->origin->owner, $name, $held], function () use ($resource, $importer, $run, $line, $values, $options, $name, $held): void {
                $query = $resource->scopedQuery();
                $found = $query->where($query->qualifyColumn($name), $held)->limit(2)->get();
                if ($found->count() > 1) {
                    throw new RefusedRow(Catalog::current()->message('imports.row.several_records'));
                }
                $this->save($resource, $importer, $run, $line, $found->first(), $values, $options);
            });

            return null;
        } catch (ValidationException $invalid) {
            return implode(' ', array_unique($invalid->validator->errors()->all()));
        } catch (RefusedRow $refused) {
            return $refused->getMessage();
        } catch (ModelNotFoundException) {
            return Catalog::current()->message('imports.row.not_found');
        } catch (AuthorizationException $denied) {
            // Laravel has words of its own where the policy gives none.
            return $denied->getMessage() === (new AuthorizationException)->getMessage() ? Catalog::current()->message('imports.row.forbidden') : $denied->getMessage();
        } catch (HttpExceptionInterface $refused) {
            return match (true) {
                $refused->getStatusCode() === 404 => Catalog::current()->message('imports.row.not_found'),
                $refused->getStatusCode() >= 500 => $this->failed($refused),
                $refused->getMessage() !== '' => $refused->getMessage(),
                default => Catalog::current()->message('imports.row.forbidden'),
            };
        } catch (Throwable $failure) {
            return $this->failed($failure);
        }
    }

    /** @throws Throwable Where the row may be written on another try. */
    private function failed(Throwable $failure): string
    {
        // The framework tells these by their message, which a hook's own error may share. So may the message of a refused
        // row, which quotes its text: the outer exceptions hold the query's values, and the driver's the row that broke a
        // constraint (23) or that has a value of the wrong kind (22). 55P03 is a lock's timeout.
        $cause = $failure;
        while ($cause->getPrevious() instanceof PDOException) {
            $cause = $cause->getPrevious();
        }
        $isDatabaseAway = $cause instanceof PDOException
            && ! in_array(substr((string) $cause->getCode(), 0, 2), ['22', '23'], true)
            && ($cause instanceof DeadlockException || $cause->getCode() === '55P03' || $this->causedByConcurrencyError($cause) || $this->causedByLostConnection($cause));
        if ($isDatabaseAway || $failure instanceof LockTimeoutException) {
            throw $failure;
        }
        report($failure);

        return Catalog::current()->message('imports.row.failed');
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    private function save(Resource $resource, Importer $importer, ImportRun $run, int $line, ?Model $record, array $values, Input $options): void
    {
        if ($record === null && $importer->isUpdateOnly) {
            throw new RefusedRow(Catalog::current()->message('imports.row.no_record'));
        }
        (new ($resource->model()))->getConnection()->transaction(function () use ($resource, $importer, $run, $line, $record, $values, $options): void {
            if ($record === null) {
                $this->create($resource, $importer, $values, $options);
            } else {
                $this->writer->update($resource, $record, $values, null, imported: array_keys($values));
            }
            $this->receipts->keep($run, $line);
        });
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    private function create(Resource $resource, Importer $importer, array $values, Input $options): void
    {
        $this->access->authorizeSave($resource, null);
        $fills = [];
        foreach ($importer->fills as [$column, $fill]) {
            $fills[$column->name()] = $fill($options);
        }
        // A blank cell of a new record leaves the value to the form's default.
        $values = array_filter(array_map(fn (mixed $value): mixed => is_array($value) ? array_filter($value, fn (mixed $one): bool => $one !== null) : $value, $values), fn (mixed $value): bool => $value !== null && $value !== []);
        $seen = $this->form->fields($resource, null, imported: array_keys([...$values, ...$fills]));
        $names = array_map(fn (Field $field): string => $field->name(), $seen);
        $sent = [...$values, ...array_map(self::sent(...), array_intersect_key($fills, array_flip($names)))];

        // A value of the host's stands where the user has no field of it.
        $this->writer->create($resource, fn (): array => [...$this->form->input($resource, $seen, $sent), ...array_diff_key($fills, array_flip($names))]);
    }

    /**
     * What the row holds of each column, as a browser sends it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $cells
     * @return array<string, mixed>
     */
    private function values(Resource $resource, Importer $importer, ImportRun $run, array $cells, Input $options, SensitiveTexts $sensitive): array
    {
        $values = $translated = [];
        foreach ($this->imports->columns($resource, $importer) as $offered) {
            $at = $run->positions[$offered->name] ?? null;
            if ($at === null) {
                continue;
            }
            $column = $offered->column;
            $text = $cells[$at] ?? '';
            if ($column->isSensitive) {
                $sensitive->add(trim($text));
            }
            $cast = $column->cast === null ? $text : ($column->cast)($text, $options);
            $text = is_string($cast) ? trim($cast) : '';
            if ($column->isSensitive) {
                $cell = new FieldCell($offered->field->importedAs(), $run->origin->timezone, $run->header[$at]);
                foreach ([$text, ...self::items($offered, $text) ?? []] as $quoted) {
                    $sensitive->add(...$cell->spellings($quoted));
                }
            }
            if ($offered->locale !== null) {
                if ($text !== '' || ! $column->isBlankIgnored) {
                    $translated[$offered->field->name()][$offered->locale] = $text === '' ? null : $text;
                }

                continue;
            }
            if ($text === '') {
                if (! $column->isBlankIgnored) {
                    $values[$offered->name] = $column->isSeveral ? [] : null;
                }

                continue;
            }
            $related = $offered->field->related;
            if ($related !== null) {
                $values[$offered->name] = $related instanceof ImportsValue ? $related->import($text, new Check($offered->name, true)) : null;

                continue;
            }
            $values[$offered->name] = $column->column instanceof RelatedColumn
                ? $this->related($offered, $column->column, $text, $run->header[$at])
                : self::value($offered, new FieldCell($offered->field->importedAs(), $run->origin->timezone, $run->header[$at]), $text);
        }

        return [...$values, ...$translated];
    }

    private static function value(OfferedColumn $offered, FieldCell $cell, string $text): mixed
    {
        if ($offered->field instanceof KeyValue) {
            return FieldCell::pairs($text);
        }
        $cast = self::castOf($offered);
        // An export writes an object as JSON.
        $json = ModelCast::isJson($cast) && $text[0] === '{' ? json_decode($text, true) : null;
        if ($json !== null) {
            return $json;
        }
        $items = self::items($offered, $text);
        if ($items !== null) {
            return array_map($cell->read(...), $items);
        }

        return $cast !== null && ValueKind::ofCast($cast) === ValueKind::Boolean ? FieldCell::boolean($text) : $cell->read($text);
    }

    private static function castOf(OfferedColumn $offered): ?string
    {
        $source = $offered->column->column;

        return $source instanceof RelatedColumn ? null : $source->cast();
    }

    /** @return list<string>|null Null for a column that holds no list. */
    private static function items(OfferedColumn $offered, string $text): ?array
    {
        $column = $offered->column;
        $isList = $column->isSeveral || $column->separator !== null || ModelCast::isJson(self::castOf($offered));

        return $isList ? ListCell::split($text, $column->separator ?? ',') : null;
    }

    /**
     * The key of the record that the text names, or those of several.
     *
     * @param  RelatedColumn<*, mixed>  $title
     * @return string|list<string>
     */
    private function related(OfferedColumn $offered, RelatedColumn $title, string $text, string $header): string|array
    {
        if (! $offered->column->isSeveral) {
            return $this->relatedKey($offered, $title, $text, $header);
        }
        $names = ListCell::split($text, $offered->column->separator ?? ',');
        $link = $offered->field instanceof ChoosesRecords ? $offered->field->link() : null;

        // The form refuses more than its field takes, before a query looks for each.
        return $link === null || count($names) > $link->maxItems
            ? $names
            : array_values(array_unique(array_map(fn (string $name): string => $this->relatedKey($offered, $title, $name, $header), $names)));
    }

    /**
     * The key of the record whose title the text is, of those that the form's field offers the user.
     *
     * @param  RelatedColumn<*, mixed>  $title
     */
    private function relatedKey(OfferedColumn $offered, RelatedColumn $title, string $text, string $header): string
    {
        $unmatched = new RefusedRow(Catalog::current()->message('imports.row.no_match', ['column' => $header, 'value' => $text]));
        $records = ($offered->field instanceof ChoosesRecords ? $offered->field->relatedRecords() : null) ?? throw $unmatched;
        foreach (array_unique(array_filter([$text, $offered->column->fallback], is_string(...))) as $name) {
            $query = $this->related->offered($records, null);
            $found = $query->where($query->qualifyColumn($title->name()), $name)->limit(2)->get();
            if ($found->count() > 1) {
                throw new RefusedRow(Catalog::current()->message('imports.row.several_match', ['column' => $header, 'value' => $name]));
            }
            $key = $found->first()?->getAttribute($records->key);
            if (is_scalar($key)) {
                return (string) $key;
            }
        }

        throw $unmatched;
    }

    /**
     * The value that the record of the row has in its table, once the field cleaned it. Null for one that no record has.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values
     */
    private function held(Resource $resource, string $name, array $values): int|float|string|null
    {
        $field = array_find($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name);
        if ($field === null || ! isset($values[$name])) {
            return null;
        }
        $value = $field->store($field->receive($values[$name]));
        $raw = blank($value) ? null : $field->column->holder()->forceFill([$name => $value])->getAttributes()[$name] ?? null;

        return is_int($raw) || is_float($raw) || is_string($raw) ? $raw : null;
    }

    /**
     * @param  list<mixed>  $record  What names it.
     * @param  callable(): void  $write
     */
    private function alone(array $record, callable $write): void
    {
        $store = $this->cache->getStore();
        if (! $store instanceof LockProvider) {
            $write();

            return;
        }
        try {
            $lock = $store->lock('halogen-import:'.hash('sha256', serialize($record)), self::LOCK_SECONDS);
            $lock->block(self::LOCK_SECONDS);
        } catch (Throwable $failure) {
            // The row wrote nothing, also where the cache is away.
            throw new LockTimeoutException("The import couldn't lock the record of a row.", previous: $failure);
        }
        try {
            $write();
        } finally {
            $lock->release();
        }
    }

    private static function sent(mixed $value): mixed
    {
        return $value instanceof BackedEnum ? $value->value : $value;
    }
}
