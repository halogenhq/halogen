<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Halogen\Files\ModalUploads;
use Halogen\Files\WaitingUpload;
use Illuminate\Http\File;
use Illuminate\Validation\ValidationException;

/** A file that the user uploaded for a related value, or for a custom field of an action's modal. */
final readonly class Upload
{
    /** @param string $name The file's name on the user's device, which they may have written themselves. */
    private function __construct(public string $name, private WaitingUpload $waiting) {}

    /** @internal */
    public static function of(WaitingUpload $waiting): self
    {
        return new self($waiting->name, $waiting);
    }

    /**
     * Takes the file that the token names, which the user uploaded in the running action's modal through a custom field
     * with `uploads()`. Store it elsewhere: the panel deletes its upload once the run succeeds, and keeps it when the run
     * fails, for the user to run the action again. A related value takes its files with `Save::upload()`.
     *
     * @param  string  $token  What the field's value holds.
     *
     * @throws ValidationException For a token that names no file that waits for a field of this modal.
     */
    public static function take(string $token): self
    {
        return self::of(app(ModalUploads::class)->take($token));
    }

    /** The file, for `Storage::putFile()` to store and for the rules of Laravel to read. */
    public function file(): File
    {
        return $this->waiting->file();
    }

    /** @internal */
    public function discard(): void
    {
        $this->waiting->delete();
    }
}
