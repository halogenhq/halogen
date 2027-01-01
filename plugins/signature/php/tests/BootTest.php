<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Signature\Signatures;
use LogicException;
use PHPUnit\Framework\Attributes\DataProvider;

final class BootTest extends TestCase
{
    #[DataProvider('disks')]
    public function test_the_pictures_need_a_private_disk_that_signs_urls(string $disk, string $problem): void
    {
        config(['filesystems.disks.vault' => ['driver' => 'local', 'root' => storage_path('vault')], 'filesystems.disks.open' => ['driver' => 's3', 'visibility' => 'public']]);
        $this->expectException(LogicException::class);
        $this->expectExceptionMessage($problem);

        $panel = Panel::make('one')->renderer(React::class)->accessFor('open-admin')->plugins([Signatures::make()->disk($disk)]);
        app()->register(new class(app(), $panel) extends PanelProvider
        {
            public function __construct(mixed $app, private readonly Panel $panel)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return $this->panel;
            }
        });
    }

    /** @return array<string, array{string, string}> */
    public static function disks(): array
    {
        return [
            'of everybody' => ['public', 'anybody reads the files of the disk [public]'],
            'set to be public' => ['open', 'anybody reads the files of the disk [open]'],
            'without links' => ['vault', 'the disk [vault] signs no URLs. Set \'serve\' => true on it'],
            'without settings' => ['gone', 'config/filesystems.php has no disk [gone]'],
        ];
    }
}
