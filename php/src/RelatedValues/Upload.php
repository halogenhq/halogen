<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Halogen\Files\WaitingUpload;
use Illuminate\Http\File;

/** A file that the user uploaded for a related value. */
final readonly class Upload
{
    /** @param string $name The file's name on the user's device, which they may have written themselves. */
    private function __construct(public string $name, private WaitingUpload $waiting) {}

    /** @internal */
    public static function of(WaitingUpload $waiting): self
    {
        return new self($waiting->name, $waiting);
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
