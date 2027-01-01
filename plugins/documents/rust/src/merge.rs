// The documents of a selection in one file. Each was made alone, so that no record's data reaches another's view.

use lopdf::{Document, Object, ObjectId, Result, dictionary};

// As deep as a page tree of Chrome's or Gotenberg's ever nests, and short of a file's loop.
const DEEPEST_TREE: usize = 64;

/// One file with the pages of `files`, in their order.
pub(crate) fn merge(files: &[Vec<u8>]) -> Result<Vec<u8>> {
    if let [file] = files {
        return Ok(file.clone());
    }
    let mut merged = Document::with_version("1.7");
    let pages = merged.new_object_id();
    let mut kids = Vec::new();
    for bytes in files {
        let mut source = Document::load_mem(bytes)?;
        source.renumber_objects_with(merged.max_id + 1);
        for page in source.get_pages().into_values() {
            for key in ["MediaBox", "CropBox", "Resources", "Rotate"] {
                if let Some(value) = inherited(&source, page, key.as_bytes()) {
                    source.get_dictionary_mut(page)?.set(key, value);
                }
            }
            resolve_links(&mut source, page)?;
            let page_dictionary = source.get_dictionary_mut(page)?;
            page_dictionary.set("Parent", pages);
            // The files' structure trees stay behind, so nothing may point into them.
            page_dictionary.remove(b"StructParents");
            kids.push(Object::Reference(page));
        }
        merged.max_id = source.max_id;
        merged.objects.extend(source.objects);
    }
    let count = i64::try_from(kids.len()).unwrap_or(i64::MAX);
    merged.objects.insert(
        pages,
        dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }.into(),
    );
    let catalog = merged.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    merged.trailer.set("Root", catalog);
    merged.prune_objects();
    let mut bytes = Vec::new();
    merged.save_to(&mut bytes)?;
    Ok(bytes)
}

// A page takes some of its entries from the tree of its own file, which the merged file doesn't have.
fn inherited(source: &Document, page: ObjectId, key: &[u8]) -> Option<Object> {
    let mut node = source.get_dictionary(page).ok()?;
    for _ in 0..DEEPEST_TREE {
        if let Ok(value) = node.get(key) {
            return Some(value.clone());
        }
        node = source
            .get_dictionary(node.get(b"Parent").ok()?.as_reference().ok()?)
            .ok()?;
    }
    None
}

// Two files may name the same anchor, so each link gets its target in place of the name.
fn resolve_links(source: &mut Document, page: ObjectId) -> Result<()> {
    let names = source
        .catalog()?
        .get_deref(b"Dests", source)
        .and_then(Object::as_dict)
        .cloned()
        .unwrap_or_default();
    for link in source.get_page_annotations_mut(page)? {
        link.remove(b"StructParent");
        if let Ok(target) = link
            .get(b"Dest")
            .and_then(Object::as_name)
            .and_then(|name| names.get(name))
        {
            link.set("Dest", target.clone());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // A file of `pages` pages whose tree gives them their paper, with a link on the first to the anchor `total` on the
    // last.
    fn statement(pages: usize, width: i64) -> Vec<u8> {
        let mut document = Document::with_version("1.7");
        let tree = document.new_object_id();
        let kids: Vec<ObjectId> = (0..pages)
            .map(|_| document.add_object(dictionary! { "Type" => "Page", "Parent" => tree }))
            .collect();
        let last = *kids.last().expect("a page");
        let link = document.add_object(dictionary! { "Type" => "Annot", "Subtype" => "Link", "Dest" => "total" });
        document
            .get_dictionary_mut(kids[0])
            .expect("the first page")
            .set("Annots", vec![link.into()]);
        let kids: Vec<Object> = kids.into_iter().map(Object::Reference).collect();
        let count = i64::try_from(kids.len()).expect("a count");
        document.objects.insert(
            tree,
            dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => count,
                "MediaBox" => vec![0.into(), 0.into(), width.into(), 842.into()],
            }
            .into(),
        );
        let anchors = dictionary! { "total" => vec![last.into(), "Fit".into()] };
        let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree, "Dests" => anchors });
        document.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        document.save_to(&mut bytes).expect("the file");
        bytes
    }

    #[test]
    fn a_merged_file_has_every_page_in_order_on_its_own_paper() -> Result<()> {
        let merged = Document::load_mem(&merge(&[statement(2, 595), statement(1, 420)])?)?;
        let widths = merged
            .get_pages()
            .into_values()
            .map(|page| merged.get_dictionary(page)?.get(b"MediaBox")?.as_array()?[2].as_i64())
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(widths, [595, 595, 420]);
        Ok(())
    }

    #[test]
    fn a_link_leads_to_the_anchor_of_its_own_file() -> Result<()> {
        let merged = Document::load_mem(&merge(&[statement(2, 595), statement(3, 420)])?)?;
        let pages: Vec<ObjectId> = merged.get_pages().into_values().collect();
        for (first, last) in [(0, 1), (2, 4)] {
            let links = merged.get_page_annotations(pages[first])?;
            assert_eq!(
                links[0].get(b"Dest")?.as_array()?[0].as_reference()?,
                pages[last],
                "the link of page {first}"
            );
        }
        Ok(())
    }

    #[test]
    fn one_file_stays_as_it_is() -> Result<()> {
        let file = statement(2, 595);
        assert_eq!(merge(std::slice::from_ref(&file))?, file);
        Ok(())
    }
}
