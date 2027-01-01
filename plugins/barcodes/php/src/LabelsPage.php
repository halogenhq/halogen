<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Halogen\CustomPage;
use Halogen\Schema\Width;
use Illuminate\Http\Request;

/** @internal The sheets of labels that `PrintLabels` leads to, and the search of a scanned code. */
final class LabelsPage extends CustomPage
{
    /** How many labels the browser draws at most. */
    private const int MOST = 2000;

    public function __construct(private readonly KeptLabels $kept) {}

    public function ability(): string
    {
        return Barcodes::ABILITY;
    }

    public function slug(): string
    {
        return 'barcodes';
    }

    public function title(): string
    {
        return __('Print labels');
    }

    public function hasNavigation(): bool
    {
        return false;
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function component(): string
    {
        return Barcodes::LABELS;
    }

    public function props(Request $request): array
    {
        return [
            ...$this->kept->find((string) $request->string('labels')) ?? abort(404),
            'mostLabels' => self::MOST,
            'words' => [
                'paper' => __('Paper'),
                'copies' => __('Copies'),
                'byQuantity' => __('By quantity'),
                'oneOfEach' => __('One of each'),
                'start' => __('Start at label'),
                'print' => __('Print'),
                'labels' => __(':count label|:count labels'),
                'sheets' => __(':count sheet|:count sheets'),
                'tooMany' => __('The browser prints at most :count labels at once. Choose fewer copies or records.'),
                'skipped' => __(':count record has no code that fits, so it has no label.|:count records have no code that fits, so they have no labels.'),
                'scale' => __('In the print window, choose the same paper and keep the scale at 100%.'),
                'preview' => __('Preview of the sheets'),
            ],
        ];
    }

    public function handlers(): array
    {
        return ['scan' => FindByCode::class];
    }
}
