<?php

declare(strict_types=1);

namespace Halogen\Documents;

use setasign\Fpdi\Fpdi;
use setasign\Fpdi\PdfParser\PdfParser;
use setasign\Fpdi\PdfParser\StreamReader;
use setasign\Fpdi\PdfParser\Type\PdfArray;
use setasign\Fpdi\PdfParser\Type\PdfDictionary;
use setasign\Fpdi\PdfParser\Type\PdfName;
use setasign\Fpdi\PdfParser\Type\PdfNumeric;
use setasign\Fpdi\PdfParser\Type\PdfType;
use setasign\Fpdi\PdfReader\DataStructure\Rectangle;
use setasign\Fpdi\PdfReader\PageBoundaries;

/**
 * Joins files in their order. Each was made alone, so that no record's data reaches another's view.
 *
 * @internal
 */
final class Merger extends Fpdi
{
    /** @param list<string> $files */
    public static function merge(array $files): string
    {
        if (count($files) === 1) {
            return $files[0];
        }
        $merger = new self(unit: 'pt');
        array_walk($files, fn (string $file) => $merger->append($file));

        return $merger->Output('S');
    }

    private function append(string $file): void
    {
        $count = $this->setSourceFile(StreamReader::createByString($file));
        $reader = $this->getPdfReader((string) $this->currentReaderId);
        $parser = $reader->getParser();
        $before = $this->PageNo();
        $numbers = [];
        for ($number = 1; $number <= $count; $number++) {
            $numbers[$reader->getPage($number)->getPageObject()->objectNumber] = $number;
        }
        // FPDI imports the links to the web alone, so those to an anchor of the file are drawn again.
        $anchors = self::entry($parser->getCatalog(), 'Dests', $parser);
        for ($number = 1; $number <= $count; $number++) {
            $page = $this->importPage($number, PageBoundaries::MEDIA_BOX, importExternalLinks: true);
            $size = (array) $this->getImportedPageSize($page);
            $this->AddPage($size['orientation'], [$size['width'], $size['height']]);
            $this->useImportedPage($page);
            $links = self::entry($reader->getPage($number)->getPageDictionary(), 'Annots', $parser);
            foreach ($links instanceof PdfArray && $anchors instanceof PdfDictionary ? $links->value : [] as $link) {
                $link = PdfType::resolve($link, $parser);
                $name = self::entry($link, 'Dest', $parser);
                $target = $name instanceof PdfName ? self::entry($anchors, $name->value, $parser) : null;
                $to = $target instanceof PdfArray ? $numbers[$target->value[0]->value] ?? null : null;
                if (! $target instanceof PdfArray || $to === null) {
                    continue;
                }
                $top = isset($target->value[3]) ? PdfType::resolve($target->value[3], $parser) : null;
                $paper = $reader->getPage($to)->getWidthAndHeight(PageBoundaries::MEDIA_BOX);
                $drawn = $this->AddLink();
                $this->SetLink($drawn, $top instanceof PdfNumeric && is_array($paper) ? $paper[1] - $top->value : 0, $before + $to);
                $box = Rectangle::byPdfArray(self::entry($link, 'Rect', $parser), $parser);
                $this->Link($box->getLlx(), $size['height'] - $box->getUry(), $box->getWidth(), $box->getHeight(), $drawn);
            }
        }
    }

    private static function entry(PdfType $from, string $key, PdfParser $parser): PdfType
    {
        return PdfType::resolve(PdfDictionary::get($from, $key), $parser);
    }
}
