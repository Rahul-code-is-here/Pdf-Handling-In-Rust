
use pdf_writer::types::{ActionType, AnnotationType};
use pdf_writer::{Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use std::fs::File;
use std::io::Write;

fn main() {
    println!("Running PDF Writer examples...\n");

    // Example 1: Create a simple PDF with text
    create_simple_pdf().expect("Failed to create simple PDF");

    // Example 2: Create a PDF with multiple pages
    create_multi_page_pdf().expect("Failed to create multi-page PDF");

    // Example 3: Create a PDF with formatted text
    create_formatted_pdf().expect("Failed to create formatted PDF");

    // Example 4: Create PDF with colors
    create_colored_pdf().expect("Failed to create colored PDF");

    // Example 5: Create PDF with shapes and graphics
    create_shapes_pdf().expect("Failed to create shapes PDF");


    println!("\n All examples completed!");
}

// STEP 2: Creating a Simple PDF with Text
fn create_simple_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let mut pdf = Pdf::new();

    // Define object references
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2); //Page Tree (holds all pages)
    let page_id = Ref::new(3);  //Page (actual page)
    let font_id = Ref::new(4);
    let content_id = Ref::new(5);

    // Write catalog
    pdf.catalog(catalog_id).pages(page_tree_id);

    // Write page tree
    pdf.pages(page_tree_id).kids([page_id]).count(1);

    // Write page
    let mut page = pdf.page(page_id);
    page.media_box(Rect::new(0.0, 0.0, 595.0, 842.0)); // A4 size
    page.parent(page_tree_id);
    page.contents(content_id);
    let mut resources = page.resources();
    resources.fonts().pair(Name(b"F1"), font_id);
    resources.finish();
    page.finish();

    // Write font (Helvetica)
    pdf.type1_font(font_id).base_font(Name(b"Helvetica"));

    // Write content stream
    let mut content = pdf_writer::Content::new();
    content.begin_text();
    content.set_font(Name(b"F1"), 24.0);
    content.next_line(100.0, 700.0);
    content.show(Str(b"Hello, PDF World!"));
    content.end_text();

    pdf.stream(content_id, &content.finish());

    // Save to file
    let bytes = pdf.finish();
    let mut file = File::create("simple_output.pdf")?;
    file.write_all(&bytes)?;
    println!("Created simple_output.pdf");

    Ok(())
}

// STEP 3: Creating Multi-Page PDF
fn create_multi_page_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let mut pdf = Pdf::new();

    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let font_id = Ref::new(3);

    // Write catalog
    pdf.catalog(catalog_id).pages(page_tree_id);

    // Write font
    pdf.type1_font(font_id).base_font(Name(b"Helvetica-Bold"));

    let mut page_ids = vec![];
    let mut next_id = 4;

    // Create 3 pages
    for i in 1..=3 {
        let page_id = Ref::new(next_id);
        let content_id = Ref::new(next_id + 1);
        next_id += 2;

        page_ids.push(page_id);

        // Write page
        let mut page = pdf.page(page_id);
        page.media_box(Rect::new(0.0, 0.0, 595.0, 842.0));
        page.parent(page_tree_id);
        page.contents(content_id);
        let mut resources = page.resources();
        resources.fonts().pair(Name(b"F1"), font_id);
        resources.finish();
        page.finish();

        // Write content
        let mut content = pdf_writer::Content::new();
        content.begin_text();
        content.set_font(Name(b"F1"), 32.0);
        content.next_line(200.0, 400.0);
        content.show(Str(format!("Page {}", i).as_bytes()));
        content.end_text();

        pdf.stream(content_id, &content.finish());
    }

    // Write page tree
    pdf.pages(page_tree_id).kids(page_ids).count(3);

    // Save to file
    let bytes = pdf.finish();
    let mut file = File::create("multi_page_output.pdf")?;
    file.write_all(&bytes)?;
    println!("Created multi_page_output.pdf with 3 pages");

    Ok(())
}

// STEP 4: Creating PDF with Formatted Text
fn create_formatted_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let mut pdf = Pdf::new();

    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let page_id = Ref::new(3);
    let font_helvetica = Ref::new(4);
    let font_helvetica_bold = Ref::new(5);
    let font_times = Ref::new(6);
    let content_id = Ref::new(7);

    // Write catalog and page tree
    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id).kids([page_id]).count(1);

    // Write page
    let mut page = pdf.page(page_id);
    page.media_box(Rect::new(0.0, 0.0, 595.0, 842.0));
    page.parent(page_tree_id);
    page.contents(content_id);
    let mut resources = page.resources();
    let mut fonts = resources.fonts();
    fonts.pair(Name(b"F1"), font_helvetica);
    fonts.pair(Name(b"F2"), font_helvetica_bold);
    fonts.pair(Name(b"F3"), font_times);
    fonts.finish();
    resources.finish();
    page.finish();

    // Write fonts
    pdf.type1_font(font_helvetica).base_font(Name(b"Helvetica"));
    pdf.type1_font(font_helvetica_bold)
        .base_font(Name(b"Helvetica-Bold"));
    pdf.type1_font(font_times).base_font(Name(b"Times-Roman"));

    // Write content with multiple text styles
    let mut content = pdf_writer::Content::new();

    // Title
    content.begin_text();
    content.set_font(Name(b"F2"), 28.0);
    content.next_line(100.0, 750.0);
    content.show(Str(b"My PDF Document"));
    content.end_text();

    // Subtitle
    content.begin_text();
    content.set_font(Name(b"F1"), 16.0);
    content.next_line(100.0, 720.0);
    content.show(Str(b"Created with Rust and pdf_writer"));
    content.end_text();

    // Body text
    content.begin_text();
    content.set_font(Name(b"F3"), 12.0);
    content.next_line(100.0, 680.0);
    content.show(Str(b"This is a sample paragraph."));
    content.end_text();

    // Another line
    content.begin_text();
    content.set_font(Name(b"F3"), 12.0);
    content.next_line(100.0, 660.0);
    content.show(Str(b"You can add multiple lines of text."));
    content.end_text();

    // Draw a line
    content.set_line_width(2.0);
    content.move_to(100.0, 640.0);
    content.line_to(500.0, 640.0);
    content.stroke();

    pdf.stream(content_id, &content.finish());

    // Save to file
    let bytes = pdf.finish();
    let mut file = File::create("formatted_output.pdf")?;
    file.write_all(&bytes)?;
    println!("Created formatted_output.pdf with styled text");

    Ok(())
}

// STEP 5: Creating PDF with Colors
fn create_colored_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let mut pdf = Pdf::new();

    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let page_id = Ref::new(3);
    let font_id = Ref::new(4);
    let content_id = Ref::new(5);

    // Write catalog, page tree, and page
    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id).kids([page_id]).count(1);

    let mut page = pdf.page(page_id);
    page.media_box(Rect::new(0.0, 0.0, 595.0, 842.0));
    page.parent(page_tree_id);
    page.contents(content_id);
    let mut resources = page.resources();
    resources.fonts().pair(Name(b"F1"), font_id);
    resources.finish();
    page.finish();

    // Write font
    pdf.type1_font(font_id).base_font(Name(b"Helvetica-Bold"));

    // Write content with colors
    let mut content = pdf_writer::Content::new();

    // Red text
    content.set_fill_rgb(1.0, 0.0, 0.0);
    content.begin_text();
    content.set_font(Name(b"F1"), 24.0);
    content.next_line(100.0, 750.0);
    content.show(Str(b"Red Text"));
    content.end_text();

    // Green text
    content.set_fill_rgb(0.0, 1.0, 0.0);
    content.begin_text();
    content.set_font(Name(b"F1"), 24.0);
    content.next_line(100.0, 700.0);
    content.show(Str(b"Green Text"));
    content.end_text();

    // Blue text
    content.set_fill_rgb(0.0, 0.0, 1.0);
    content.begin_text();
    content.set_font(Name(b"F1"), 24.0);
    content.next_line(100.0, 650.0);
    content.show(Str(b"Blue Text"));
    content.end_text();

    // Purple filled rectangle
    content.set_fill_rgb(0.5, 0.0, 0.5);
    content.rect(100.0, 580.0, 200.0, 50.0);
    content.fill_nonzero();

    pdf.stream(content_id, &content.finish());

    // Save to file
    let bytes = pdf.finish();
    let mut file = File::create("colored_output.pdf")?;
    file.write_all(&bytes)?;
    println!("Created colored_output.pdf with colored text and shapes");

    Ok(())
}

// STEP 6: Creating PDF with Shapes and Graphics
fn create_shapes_pdf() -> Result<(), Box<dyn std::error::Error>> {
    let mut pdf = Pdf::new();

    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let page_id = Ref::new(3);
    let font_id = Ref::new(4);
    let content_id = Ref::new(5);

    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id).kids([page_id]).count(1);

    let mut page = pdf.page(page_id);
    page.media_box(Rect::new(0.0, 0.0, 595.0, 842.0));
    page.parent(page_tree_id);
    page.contents(content_id);
    let mut resources = page.resources();
    resources.fonts().pair(Name(b"F1"), font_id);
    resources.finish();
    page.finish();

    pdf.type1_font(font_id).base_font(Name(b"Helvetica"));

    // Create content with shapes
    let mut content = pdf_writer::Content::new();

    // Title
    content.begin_text();
    content.set_font(Name(b"F1"), 16.0);
    content.next_line(100.0, 800.0);
    content.show(Str(b"Shapes and Graphics"));
    content.end_text();

    // Rectangle with red stroke
    content.set_stroke_rgb(1.0, 0.0, 0.0);
    content.set_line_width(3.0);
    content.rect(100.0, 700.0, 150.0, 80.0);
    content.stroke();

    // Filled blue rectangle
    content.set_fill_rgb(0.0, 0.5, 1.0);
    content.rect(300.0, 700.0, 150.0, 80.0);
    content.fill_nonzero();

    // Circle (approximated with Bezier curves)
    content.set_stroke_rgb(0.0, 1.0, 0.0);
    content.set_line_width(2.0);
    let cx = 150.0;
    let cy = 600.0;
    let r = 50.0;
    let k = 0.552284749831; // 4/3 * (sqrt(2) - 1)

    content.move_to(cx, cy + r);
    content.cubic_to(cx + k * r, cy + r, cx + r, cy + k * r, cx + r, cy);
    content.cubic_to(cx + r, cy - k * r, cx + k * r, cy - r, cx, cy - r);
    content.cubic_to(cx - k * r, cy - r, cx - r, cy - k * r, cx - r, cy);
    content.cubic_to(cx - r, cy + k * r, cx - k * r, cy + r, cx, cy + r);
    content.stroke();

    // Triangle
    content.set_stroke_rgb(1.0, 0.5, 0.0);
    content.set_line_width(2.0);
    content.move_to(375.0, 650.0);
    content.line_to(325.0, 550.0);
    content.line_to(425.0, 550.0);
    content.close_path();
    content.stroke();

    // Line
    content.set_stroke_rgb(0.5, 0.0, 0.5);
    content.set_line_width(4.0);
    content.move_to(100.0, 500.0);
    content.line_to(450.0, 500.0);
    content.stroke();

    pdf.stream(content_id, &content.finish());

    let bytes = pdf.finish();
    let mut file = File::create("shapes_output.pdf")?;
    file.write_all(&bytes)?;
    println!("Created shapes_output.pdf with various shapes");

    Ok(())
}


