<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FileUpload extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'FileUpload'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<string>|Absent  $acceptedFileTypes
     * @param  list<AspectRatio>|Absent  $imageEditorAspectRatios
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array|Absent $acceptedFileTypes = Absent::Property,
        public bool|Absent $appendFiles = Absent::Property,
        public AspectRatio|Absent $automaticallyCropTo = Absent::Property,
        public int|Absent $automaticallyResizeToWidth = Absent::Property,
        public bool|Absent $avatar = Absent::Property,
        public bool|Absent $circleCropper = Absent::Property,
        public bool|Absent $downloadable = Absent::Property,
        public string|Absent $fileNamesField = Absent::Property,
        public bool|Absent $image = Absent::Property,
        public AspectRatio|Absent $imageAspectRatio = Absent::Property,
        public ImageDimensions|Absent $imageDimensions = Absent::Property,
        public bool|Absent $imageEditor = Absent::Property,
        public array|Absent $imageEditorAspectRatios = Absent::Property,
        public int|Absent $maxFiles = Absent::Property,
        public int|Absent $maxParallelUploads = Absent::Property,
        public int|Absent $maxSize = Absent::Property,
        public int|Absent $minFiles = Absent::Property,
        public int|Absent $minSize = Absent::Property,
        public bool|Absent $multiple = Absent::Property,
        public bool|Absent $openable = Absent::Property,
        public PanelLayout|Absent $panelLayout = Absent::Property,
        public bool|Absent $reorderable = Absent::Property,
        public bool|Absent $withoutDeleting = Absent::Property,
        public bool|Absent $withoutPasting = Absent::Property,
        public bool|Absent $withoutPreviews = Absent::Property,
        public bool|Absent $withoutReorderingButtons = Absent::Property,
    ) {}
}
