<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Files\AcceptedTypes;
use Halogen\Files\FileStorage;

/**
 * The images that an editor's text shows.
 *
 * @internal
 */
trait AttachesFiles
{
    /** @var list<string> */
    private array $acceptedFileTypes = ['image/png', 'image/jpeg', 'image/gif', 'image/webp'];

    private int $maxFileSize = 12_288;

    private string $directory = '';

    private ?FileStorage $storage = null;

    /** @internal */
    public private(set) bool $keepsFilesOfDeletedRecord = false;

    /** The MIME types that an attached image may have, which the server reads from its content. */
    public function fileAttachmentsAcceptedFileTypes(string $type, string ...$others): static
    {
        $this->acceptedFileTypes = array_values([$type, ...$others]);

        return $this;
    }

    public function fileAttachmentsMaxSize(int $kilobytes): static
    {
        $this->maxFileSize = $kilobytes;

        return $this;
    }

    public function fileAttachmentsDisk(string $name): static
    {
        $this->storage = $this->storage()->onDisk($name);

        return $this;
    }

    public function fileAttachmentsDirectory(string $directory): static
    {
        $this->directory = trim($directory, '/');

        return $this;
    }

    /** Leaves the images on the disk when their record is deleted. */
    public function withoutDeletingFilesWithRecord(): static
    {
        $this->keepsFilesOfDeletedRecord = true;

        return $this;
    }

    public function directoryOfFiles(): string
    {
        return $this->directory;
    }

    public function fileRules(): array
    {
        return ['image', (new AcceptedTypes($this->acceptedFileTypes))(...), "max:{$this->maxFileSize}"];
    }

    public function nameFor(string $name): ?string
    {
        return null;
    }

    /** @return array<string, bool> */
    private function attachmentProblems(): array
    {
        return [
            'takes images of no size: give `fileAttachmentsMaxSize()` one kilobyte at least.' => $this->maxFileSize < 1,
            (string) $this->storage()->problem() => $this->storage()->problem() !== null,
        ];
    }
}
