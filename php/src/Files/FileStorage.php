<?php

declare(strict_types=1);

namespace Halogen\Files;

use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Storage;
use InvalidArgumentException;

/**
 * The disk that holds a field's or a column's files, and who reads them.
 *
 * @internal
 */
final readonly class FileStorage
{
    public function __construct(private ?string $disk = null, private ?FileVisibility $visibility = null) {}

    public function onDisk(string $disk): self
    {
        return new self($disk, $this->visibility);
    }

    public function visible(FileVisibility $visibility): self
    {
        return new self($this->disk, $visibility);
    }

    public function name(): string
    {
        return $this->disk ?? config()->string('filesystems.default');
    }

    public function disk(): FilesystemAdapter
    {
        return Storage::disk($this->name());
    }

    public function isPublic(): bool
    {
        return $this->visibility === FileVisibility::Public
            || $this->visibility === null && config("filesystems.disks.{$this->name()}.visibility") === FileVisibility::Public->value;
    }

    /**
     * The options that Laravel stores a file with. AWS refuses the ACL that `public` asks for on a bucket of its
     * defaults, where the bucket's policy makes its files public, so only the disk's own configuration asks for it.
     *
     * @return array{visibility?: string}
     */
    public function options(): array
    {
        return $this->isPublic() ? [] : ['visibility' => FileVisibility::Private->value];
    }

    /** For the boot check. */
    public function problem(): ?string
    {
        try {
            $this->disk();
        } catch (InvalidArgumentException $error) {
            return "names a disk that the application lacks: {$error->getMessage()}";
        }

        return null;
    }
}
