<?php

declare(strict_types=1);

namespace Halogen\Files;

/** @internal */
trait KeepsFiles
{
    private ?FileStorage $storage = null;

    /**
     * The disk of `config/filesystems.php` that holds the files. A public disk's have public URLs. Any other's have signed
     * URLs that last 30 minutes, for the records that the user may view.
     */
    public function disk(string $name): static
    {
        $this->storage = ($this->storage ?? new FileStorage)->onDisk($name);

        return $this;
    }

    /** Whether anyone with a file's URL reads it, in place of what the disk's configuration says. */
    public function visibility(FileVisibility $visibility): static
    {
        $this->storage = ($this->storage ?? new FileStorage)->visible($visibility);

        return $this;
    }
}
