<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\SelectFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Database\Eloquent\Builder;

final class ExtendedPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('extended')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')->activityLog()
            ->resources([CourseResource::class, LessonResource::class, ExerciseResource::class])
            ->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
                if ($resource->parentResource() === null) {
                    $additions->addRecordActions([Pin::class])->addBulkActions([PinSelected::class])->addRecordHeaderActions([Proofread::class])->addHeaderActions([Announce::class]);
                }
            })
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions): ?ResourceAdditions => $resource->model() !== Course::class ? null : $additions
                ->addColumns([TextColumn::loaded('letters', Pin::lettersOf(...))->label('Letters')])
                ->addFilters([SelectFilter::query('length')->options(['short' => 'Short'])->queryUsing(fn (Builder $query) => $query->whereRaw('length(title) < 5'))]));
    }
}
