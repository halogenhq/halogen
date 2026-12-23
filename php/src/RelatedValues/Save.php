<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Closure;
use Illuminate\Validation\ValidationException;

/** What a related value is saved for. */
final readonly class Save
{
    /**
     * @internal
     *
     * @param  string  $field  The field's name, which an error is under.
     * @param  bool  $created  Whether the save created the record.
     * @param  Closure(string): Upload  $uploads
     * @param  Closure(Closure(): mixed): mixed  $rollbacks
     */
    public function __construct(public string $field, public bool $created, private Closure $uploads, private Closure $rollbacks) {}

    /**
     * Takes the file that the token stands for. Its upload is deleted once the record is saved, so store the file elsewhere.
     *
     * @throws ValidationException
     */
    public function upload(string $token): Upload
    {
        return ($this->uploads)($token);
    }

    /**
     * Undoes what the transaction doesn't, such as a stored file, where the save fails later.
     *
     * @param  Closure(): mixed  $undo
     */
    public function onRollback(Closure $undo): void
    {
        ($this->rollbacks)($undo);
    }
}
