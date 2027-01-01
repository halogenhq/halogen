<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\Merger;
use Halogen\Documents\PrintedDocument;
use PHPUnit\Framework\TestCase;
use setasign\Fpdi\PdfParser\PdfParser;
use setasign\Fpdi\PdfParser\StreamReader;
use setasign\Fpdi\PdfParser\Type\PdfArray;
use setasign\Fpdi\PdfParser\Type\PdfDictionary;
use setasign\Fpdi\PdfParser\Type\PdfType;
use setasign\Fpdi\PdfReader\PageBoundaries;
use setasign\Fpdi\PdfReader\PdfReader;

final class MergerTest extends TestCase
{
    /** A file of pages on a paper of the width, with a link on the first to the anchor `total` on the last. */
    private static function statement(int $pages, int $width): string
    {
        $kids = array_map(fn (int $page): string => ($page + 3).' 0 R', range(1, $pages));
        $objects = [
            '<< /Type /Catalog /Pages 2 0 R /Dests << /total ['.$kids[$pages - 1].' /XYZ 0 800 0] >> >>',
            '<< /Type /Pages /Kids ['.implode(' ', $kids)."] /Count {$pages} /MediaBox [0 0 {$width} 842] >>",
            '<< /Type /Annot /Subtype /Link /Rect [0 0 100 20] /Dest /total >>',
        ];
        foreach ($kids as $at => $kid) {
            $objects[] = '<< /Type /Page /Parent 2 0 R /Resources << >>'.($at === 0 ? ' /Annots [3 0 R]' : '').' >>';
        }
        $file = "%PDF-1.7\n";
        $offsets = [];
        foreach ($objects as $at => $object) {
            $offsets[] = strlen($file);
            $file .= ($at + 1)." 0 obj\n{$object}\nendobj\n";
        }
        $table = strlen($file);
        $size = count($objects) + 1;

        return $file."xref\n0 {$size}\n0000000000 65535 f \n".implode('', array_map(fn (int $offset): string => sprintf("%010d 00000 n \n", $offset), $offsets))
            ."trailer\n<< /Size {$size} /Root 1 0 R >>\nstartxref\n{$table}\n%%EOF\n";
    }

    public function test_a_merged_file_has_every_page_in_order_and_each_link_leads_to_its_own_file(): void
    {
        $parser = new PdfParser(StreamReader::createByString(Merger::merge([self::statement(2, 595), self::statement(1, 420)])));
        $file = new PdfReader($parser);
        $this->assertSame(3, $file->getPageCount());
        $widths = array_map(fn (int $page): float => (float) ((array) $file->getPage($page)->getWidthAndHeight(PageBoundaries::MEDIA_BOX))[0], [1, 2, 3]);
        $this->assertSame([595.0, 595.0, 420.0], $widths);

        // The first file's link leads to its second page, and the second file's to its only one.
        foreach ([1 => 2, 3 => 3] as $from => $to) {
            $links = PdfType::resolve(PdfDictionary::get($file->getPage($from)->getPageDictionary(), 'Annots'), $parser);
            $this->assertInstanceOf(PdfArray::class, $links);
            $this->assertCount(1, $links->value);
            $target = PdfType::resolve(PdfDictionary::get(PdfType::resolve($links->value[0], $parser), 'Dest'), $parser);
            $this->assertInstanceOf(PdfArray::class, $target);
            $this->assertSame($file->getPage($to)->getPageObject()->objectNumber, $target->value[0]->value);
        }
    }

    public function test_one_file_is_merged_as_it_is(): void
    {
        $this->assertSame(self::statement(1, 595), Merger::merge([self::statement(1, 595)]));
    }

    public function test_a_files_name_keeps_its_words_and_loses_what_a_path_reads(): void
    {
        foreach (['Hóa đơn 12/2026' => 'Hóa đơn 12-2026.pdf', '../../etc/passwd' => '..-..-etc-passwd.pdf', 'Invoice 7.pdf' => 'Invoice 7.pdf', "Invoice\r\n7" => 'Invoice  7.pdf'] as $name => $expected) {
            $this->assertSame($expected, PrintedDocument::fileName($name));
        }
        $this->assertSame(184, strlen(PrintedDocument::fileName(str_repeat('a', 400))));
    }
}
