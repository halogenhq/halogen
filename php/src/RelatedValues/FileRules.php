<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

use Closure;
use Halogen\Files\AcceptedTypes;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomFieldUpload;

/** Which files a related value takes. */
final class FileRules
{
    /** @var list<string> */
    private array $acceptedFileTypes = [];

    private bool $isImage = false;

    private ?int $minSize = null;

    private ?int $maxSize = null;

    public static function make(): self
    {
        return new self;
    }

    /** MIME types such as `application/pdf` and `image/*`, or extensions such as `pdf`. The server reads the type from the file's content. */
    public function acceptedFileTypes(string ...$types): self
    {
        $this->acceptedFileTypes = array_values($types);

        return $this;
    }

    /** Takes images alone. An SVG is none, since it may hold a script. */
    public function image(): self
    {
        $this->isImage = true;

        return $this;
    }

    public function minSize(int $kilobytes): self
    {
        $this->minSize = $kilobytes;

        return $this;
    }

    /** PHP's own `upload_max_filesize` and `post_max_size` come first. */
    public function maxSize(int $kilobytes): self
    {
        $this->maxSize = $kilobytes;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<string|Closure>
     */
    public function rules(): array
    {
        return [
            ...($this->isImage ? ['image'] : []),
            ...($this->acceptedFileTypes === [] ? [] : [(new AcceptedTypes($this->acceptedFileTypes))(...)]),
            ...($this->minSize === null ? [] : ["min:{$this->minSize}"]),
            ...($this->maxSize === null ? [] : ["max:{$this->maxSize}"]),
        ];
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return array_any([$this->minSize, $this->maxSize], fn (?int $size): bool => $size !== null && $size < 1) ? ['takes files of a size under one.'] : [];
    }

    /** @internal */
    public function toSchema(): CustomFieldUpload
    {
        return new CustomFieldUpload(
            acceptedFileTypes: $this->acceptedFileTypes ?: Absent::Property,
            image: $this->isImage ?: Absent::Property,
            maxSize: $this->maxSize ?? Absent::Property,
            minSize: $this->minSize ?? Absent::Property,
        );
    }
}
