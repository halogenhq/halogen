<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Files\TakesUploads;
use Halogen\Files\Uploads;
use Halogen\Form\Field;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\HeldValue;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Save;
use Halogen\RelatedValues\Upload;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Stores\StoredRecord;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/**
 * The fields of a form whose values no column of the record holds, and which a class of the host's or a plugin's reads
 * and writes.
 *
 * @internal
 */
#[Scoped]
final readonly class RelatedFields
{
    public function __construct(private Uploads $uploads, private Factory $validator) {}

    /**
     * @param  array<Field>  $fields
     * @return array<string, Field>
     */
    public static function of(array $fields): array
    {
        $fields = array_filter($fields, fn (Field $field): bool => $field->related !== null);

        return array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
    }

    /**
     * What each field holds of the record, as its cast has it.
     *
     * @param  array<Field>  $fields
     * @return array<string, HeldValue> By the field's name.
     */
    public function held(Model $record, array $fields): array
    {
        $held = [];
        foreach (self::of($fields) as $name => $field) {
            $loaded = $record->exists ? $field->related?->load(new Collection([$record])) : [];
            $loaded = is_iterable($loaded) ? iterator_to_array($loaded) : [];
            $key = $record->getKey();
            $held[$name] = self::cast($field, is_int($key) || is_string($key) ? $loaded[$key] ?? null : null);
        }

        return $held;
    }

    /**
     * @param  array<Field>  $fields
     * @return array<string, string>
     */
    public function versions(Model $record, array $fields): array
    {
        $versions = [];
        foreach ($this->held($record, $fields) as $name => $held) {
            $versions[$name] = json_encode(self::of($fields)[$name]->related?->version($held->getAttribute($name)), JSON_THROW_ON_ERROR);
        }

        return $versions;
    }

    /**
     * What a save of the values would change, as the form holds each value. Nothing is saved.
     *
     * @param  array<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, Change>
     */
    public function changed(?Model $record, array $fields, array $values, RecordValues $shown): array
    {
        $fields = array_intersect_key(self::of($fields), $values);
        $held = $record === null ? [] : $this->held($record, $fields);
        $changes = [];
        foreach ($fields as $name => $field) {
            $before = $held[$name] ?? self::cast($field, null);
            $after = self::cast($field, $values[$name]);
            if (json_encode($field->related?->version($before->getAttribute($name)), JSON_THROW_ON_ERROR) !== json_encode($field->related?->version($after->getAttribute($name)), JSON_THROW_ON_ERROR)) {
                $changes[$name] = new Change($shown->attributes($before, [$name])[$name] ?? null, $shown->attributes($after, [$name])[$name] ?? null);
            }
        }

        return $changes;
    }

    /** @param mixed $value A value that the field's rules let through, or that a hook of the resource gave. */
    public static function cast(Field $field, mixed $value): HeldValue
    {
        return HeldValue::of($field->name(), (string) $field->related?->cast(), $value);
    }

    /**
     * @param  mixed  $value  As the browser sent it.
     *
     * @throws ValidationException
     */
    public function check(CheckedForm $form, Field $field, mixed $value): void
    {
        $name = $field->name();
        $value = $field->storeOrBlank($value);
        if ($field->related instanceof OffersOptions) {
            $held = RelatedRecords::keys($form->stored[$name] ?? null) ?? [];
            $options = $field->related->options($form->record);
            foreach (RelatedRecords::keys($value) ?? [] as $one) {
                if (! $options->takes($one, $held)) {
                    throw ValidationException::withMessages([$name => Catalog::current()->message('validation.in', ['attribute' => $field->attribute()])]);
                }
            }
        }
        $field->related?->check($form->record, self::cast($field, $value)->getAttribute($name), new Check(
            $name,
            $form->operation === Operation::Create,
            fn (string $token): ?Upload => $this->upload($form->resource, $field, $token),
        ));
    }

    /**
     * Call it in the save's transaction, once the record's row is written.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $values  Those of the form.
     * @return array<string, Change> Those that changed.
     */
    public function save(Resource $resource, Model $record, array $values, bool $isCreated): array
    {
        $changes = [];
        foreach (self::of($resource->resolveForm()->fields) as $name => $field) {
            if (array_key_exists($name, $values)) {
                $changes[$name] = $field->related?->save($record, self::cast($field, $values[$name])->getAttribute($name), $this->saving($resource, $record, $field, $isCreated));
            }
        }

        return array_filter($changes);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $names  The fields whose values the copy takes.
     */
    public function replicate(Resource $resource, Model $source, Model $copy, array $names): void
    {
        foreach (array_intersect_key(self::of($resource->resolveForm()->fields), array_flip($names)) as $field) {
            $field->related?->replicate($source, $copy, $this->saving($resource, $copy, $field, true));
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function saving(Resource $resource, Model $record, Field $field, bool $isCreated): Save
    {
        $connection = StoredRecord::connection($resource, $record);

        return new Save($field->name(), $isCreated, function (string $token) use ($resource, $field, $connection): Upload {
            $upload = $this->upload($resource, $field, $token)
                ?? throw ValidationException::withMessages([$field->name() => Catalog::current()->message('validation.in', ['attribute' => $field->attribute()])]);
            $connection->afterCommit(fn () => rescue(fn () => $upload->discard()));

            return $upload;
        }, $connection->afterRollBack(...));
    }

    /** @param \Halogen\Resource<*> $resource */
    private function upload(Resource $resource, Field $field, string $token): ?Upload
    {
        if (! $field instanceof TakesUploads || ! $field->takesFiles()) {
            return null;
        }
        $waiting = $this->uploads->waiting($token, Uploads::target($resource->path(), $field->name()));
        $isValid = $waiting !== null && ! $this->validator->make(['file' => $waiting->file()], ['file' => ['bail', ...$field->fileRules()]])->fails();

        return $isValid ? Upload::of($waiting) : null;
    }
}
