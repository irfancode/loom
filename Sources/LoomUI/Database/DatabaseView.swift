import SwiftUI
import LoomCore

public struct DatabaseView: View {
    let page: LoomPage
    @State private var rows: [DatabaseRow] = []
    @State private var columns: [String] = ["Name", "Status", "Assignee", "Due Date"]

    public init(page: LoomPage) {
        self.page = page
    }

    public var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(page.title)
                    .font(.title)
                    .fontWeight(.bold)
                Spacer()
                Button(action: { addRow() }) {
                    Label("Add", systemImage: "plus")
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.small)
            }
            .padding()

            tableHeader
            Divider()
            tableRows
        }
    }

    private var tableHeader: some View {
        HStack(spacing: 0) {
            ForEach(columns, id: \.self) { column in
                Text(column)
                    .font(.caption)
                    .fontWeight(.semibold)
                    .foregroundColor(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 6)
            }
        }
        .background(Color(nsColor: .controlBackgroundColor))
    }

    private var tableRows: some View {
        List {
            ForEach(rows) { row in
                HStack(spacing: 0) {
                    Text(row.properties["Name"] ?? "")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 8)
                    Text(row.properties["Status"] ?? "")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 8)
                    Text(row.properties["Assignee"] ?? "")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 8)
                    Text(row.properties["Due Date"] ?? "")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 8)
                }
                .padding(.vertical, 4)
            }
        }
        .listStyle(.plain)
    }

    private func addRow() {
        let newRow = DatabaseRow(
            id: UUID().uuidString,
            databaseId: page.id,
            properties: [
                "Name": "New item",
                "Status": "Backlog",
                "Assignee": "",
                "Due Date": ""
            ]
        )
        rows.append(newRow)
    }
}

struct DatabaseRow: Identifiable, Codable {
    var id: String
    var databaseId: String
    var properties: [String: String]
    var createdAt: Date = .init()
    var updatedAt: Date = .init()
}
