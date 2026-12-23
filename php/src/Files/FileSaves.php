<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\Eloquent\Column;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Http\Catalog;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;
use RuntimeException;

/**
 * Turns the tokens of a write into files of the record's own. The disk follows the database: a rollback deletes what the
 * write stored, and only a commit deletes the uploads that it took and the files that it replaced.
 *
 * @internal
 */
final readonly class FileSaves
{
    public function __construct(private Uploads $uploads, private PanelResources $resources, private Factory $validator) {}

    /**
     * What is wrong with a value that the browser sent. It may name a file that the record holds in this field, and else
     * only an upload of the user's own that passes the field's rules.
     *
     * @param  Resource<*>  $resource
     */
    public function problem(Resource $resource, FileUpload $field, mixed $value, ?Model $record): ?string
    {
        $held = $this->held($field, $record);
        foreach (is_array($value) ? $value : [$value] as $item) {
            if (in_array($item, $held, true)) {
                continue;
            }
            $upload = is_string($item) ? $this->uploads->waiting($item, Uploads::target($resource->slug(), $field->name())) : null;
            if ($upload === null) {
                return $this->refusal($field);
            }
            $problem = $this->validator->make(['file' => $upload->file()], ['file' => ['bail', ...$field->fileRules()]], attributes: ['file' => $field->attribute()])->errors()->first();
            if ($problem !== '') {
                return $problem;
            }
        }

        return null;
    }

    /**
     * Call it in the write's transaction, on the record as it is there.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $attributes  What the form submitted.
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function store(Resource $resource, array $fields, Model $record, array $attributes): array
    {
        /** @var list<array{FileStorage, string}> $stored */
        $stored = [];
        $record->getConnection()->afterRollBack(function () use (&$stored): void {
            foreach ($stored as [$storage, $path]) {
                rescue(fn () => $storage->disk()->delete($path));
            }
        });
        foreach ($fields as $field) {
            if (! $field instanceof FileUpload || ! array_key_exists($field->name(), $attributes)) {
                continue;
            }
            $held = $this->held($field, $record);
            $names = self::namesOf($field->names, $held, $record);
            $kept = $taken = [];
            foreach (FileUpload::paths($attributes[$field->name()]) as $item) {
                if (in_array($item, $held, true)) {
                    $kept[$item] = $names[$item] ?? null;

                    continue;
                }
                $upload = $this->uploads->waiting($item, Uploads::target($resource->slug(), $field->name()))
                    ?? throw ValidationException::withMessages([$field->name() => $this->refusal($field)]);
                $file = $upload->file();
                $path = FileName::stored($field->directoryOfFiles(), $file, $field->nameFor($upload->name));
                $stored[] = [$field->storage(), $path];
                if ($field->storage()->disk()->putFileAs(dirname($path) === '.' ? '' : dirname($path), $file, basename($path), $field->storage()->visibility()) === false) {
                    throw new RuntimeException("A file could not be written to the disk [{$field->storage()->name()}].");
                }
                $kept[$path] = $upload->name;
                $taken[] = $upload;
            }
            $paths = array_map(strval(...), array_keys($kept));
            $attributes[$field->name()] = $field->isList() ? $paths : $paths[0] ?? null;
            if ($field->names !== null) {
                $attributes[$field->names->name()] = $field->isList() ? array_filter($kept, is_string(...)) : ($paths === [] ? null : $kept[$paths[0]]);
            }
            $record->getConnection()->afterCommit(function () use ($taken, $field, $held, $paths): void {
                foreach ($taken as $upload) {
                    rescue(fn () => $upload->delete());
                }
                $this->forget($field, array_diff($held, $paths));
            });
        }

        return $attributes;
    }

    /**
     * Call it in the transaction that deletes the record, while its attributes are there.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function delete(Resource $resource, Model $record): void
    {
        foreach ($resource->resolveForm()->fields as $field) {
            if ($field instanceof FileUpload && ! $field->keepsFilesOfDeletedRecord) {
                $held = $this->held($field, $record);
                $record->getConnection()->afterCommit(fn () => $this->forget($field, $held));
            }
        }
    }

    /**
     * Deletes the files that the field stored and that no record holds any more. One in the trash still holds its own.
     *
     * @param  array<string>  $paths
     */
    private function forget(FileUpload $field, array $paths): void
    {
        foreach ($paths as $path) {
            if (FileName::isStored($field->directoryOfFiles(), $path)) {
                // A look-up that fails keeps the file.
                rescue(fn () => $this->isHeld($field->storage(), FileName::token($field->directoryOfFiles(), $path)) || $field->storage()->disk()->delete($path));
            }
        }
    }

    // Any record of the panel's, another tenant's too, since a host may copy a path from one to another.
    private function isHeld(FileStorage $storage, string $token): bool
    {
        foreach ($this->resources->all() as $resource) {
            foreach ($resource->resolveForm()->fields as $field) {
                if ($field instanceof FileUpload && $field->storage()->name() === $storage->name()) {
                    $model = new ($resource->model());
                    if ($model->newQueryWithoutScopes()->whereLike($model->qualifyColumn($field->name()), "%{$token}%", caseSensitive: true)->exists()) {
                        return true;
                    }
                }
            }
        }

        return false;
    }

    /** @return list<string> The paths that the browser may send back: the record's, or those that a new one starts with. */
    private function held(FileUpload $field, ?Model $record): array
    {
        return FileUpload::paths($record?->exists === true ? $record->getAttribute($field->name()) : $field->defaults()[$field->name()] ?? null);
    }

    private function refusal(FileUpload $field): string
    {
        return Catalog::current()->message('validation.in', ['attribute' => $field->attribute()]);
    }

    /**
     * The names that the record keeps of its files. The files of a list have theirs by path.
     *
     * @param  Column<Model, mixed>|null  $column
     * @param  list<string>  $paths
     * @return array<string, string>
     */
    public static function namesOf(?Column $column, array $paths, Model $record): array
    {
        $names = $column === null ? null : $record->getAttribute($column->name());
        $names = $names instanceof Arrayable ? $names->toArray() : $names;
        if (is_string($names)) {
            return $paths === [] ? [] : [$paths[0] => $names];
        }

        /** @var array<string, string> */
        return is_array($names) ? array_filter($names, is_string(...)) : [];
    }
}
