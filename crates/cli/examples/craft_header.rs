// TEMP probe: emit the leading header line for an arbitrary n_cells, so we can craft a
// self-consistent record (matching constants_content_fp) that the reproduce gate accepts.
use ages_constants::ConstantsTable;
use ages_edge::project_header;
use ages_world::Header;

fn main() {
    let n: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut constants = ConstantsTable::provisional();
    constants.n_cells_default = n;
    let header = Header::new(42, constants, 6.371e6);
    let line = project_header(&header);
    println!("{}", serde_json::to_string(&line).unwrap());
}
