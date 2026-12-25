<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Form\FileUpload;
use Halogen\Schema\Operation;

/** The papers as the reading room shows them. */
final class ReadingPaperResource extends PaperResource
{
    public function slug(): string
    {
        return 'papers';
    }

    /** One field for each page. */
    protected function covers(Columns $paper): array
    {
        return [
            ...array_map(fn (FileUpload $cover): FileUpload => $cover->hiddenOn(Operation::Edit), parent::covers($paper)),
            ...array_map(fn (FileUpload $cover): FileUpload => $cover->hiddenOn(Operation::Create), parent::covers($paper)),
        ];
    }

    public function infolist(Columns $paper): Infolist
    {
        return Infolist::make([
            ImageEntry::make($paper->cover)->alt('Cover')->disk('local')->checkFileExistence(),
            FileEntry::make($paper->scans)->disk('local')->fileNames($paper->scan_names)->placeholder('No scans')->columnSpanFull(),
            ImageEntry::make($paper->poster)->decorative()->disk('public')->visibleFor('publicize'),
        ]);
    }
}
