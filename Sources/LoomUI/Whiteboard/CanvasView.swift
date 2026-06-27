import SwiftUI

public struct CanvasView: View {
    let title: String
    @State private var elements: [CanvasElement] = []
    @State private var offset: CGSize = .zero
    @State private var scale: CGFloat = 1.0

    public init(title: String) {
        self.title = title
    }

    public var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text(title)
                    .font(.title)
                    .fontWeight(.bold)
                Spacer()
                HStack(spacing: 8) {
                    Button(action: { scale = max(0.5, scale - 0.1) }) {
                        Image(systemName: "minus.magnifyingglass")
                    }
                    Text("\(Int(scale * 100))%")
                        .font(.caption)
                        .foregroundColor(.secondary)
                        .frame(width: 40)
                    Button(action: { scale = min(3.0, scale + 0.1) }) {
                        Image(systemName: "plus.magnifyingglass")
                    }
                    Button(action: { addStickyNote() }) {
                        Label("Sticky", systemImage: "square.and.pencil")
                    }
                    .buttonStyle(.borderedProminent)
                    .controlSize(.small)
                }
            }
            .padding()

            Divider()

            GeometryReader { geo in
                ZStack {
                    Color(nsColor: .textBackgroundColor)
                        .overlay(
                            gridPattern
                                .opacity(0.3)
                        )

                    ForEach(elements) { element in
                        DraggableCanvasElement(element: element, onMove: { id, newPos in
                            if let idx = elements.firstIndex(where: { $0.id == id }) {
                                elements[idx].position = newPos
                            }
                        })
                    }

                    Text("Drop content here or use / to add elements")
                        .font(.subheadline)
                        .foregroundColor(.secondary)
                        .opacity(elements.isEmpty ? 0.6 : 0)
                }
                .scaleEffect(scale)
                .gesture(
                    MagnificationGesture()
                        .onChanged { value in
                            scale = max(0.5, min(3.0, value.magnitude))
                        }
                )
            }
        }
    }

    private var gridPattern: some View {
        Canvas { context, size in
            let spacing: CGFloat = 40 * scale
            for x in stride(from: 0, through: size.width, by: spacing) {
                var path = Path()
                path.move(to: CGPoint(x: x, y: 0))
                path.addLine(to: CGPoint(x: x, y: size.height))
                context.stroke(path, with: .color(.secondary.opacity(0.15)), lineWidth: 0.5)
            }
            for y in stride(from: 0, through: size.height, by: spacing) {
                var path = Path()
                path.move(to: CGPoint(x: 0, y: y))
                path.addLine(to: CGPoint(x: size.width, y: y))
                context.stroke(path, with: .color(.secondary.opacity(0.15)), lineWidth: 0.5)
            }
        }
    }

    private func addStickyNote() {
        let element = CanvasElement(
            id: UUID().uuidString,
            type: .stickyNote,
            content: "Double-click to edit",
            position: CGPoint(
                x: CGFloat.random(in: 100...400),
                y: CGFloat.random(in: 100...400)
            ),
            size: CGSize(width: 200, height: 150),
            color: .yellow
        )
        elements.append(element)
    }
}

struct CanvasElement: Identifiable, Sendable {
    var id: String
    var type: CanvasElementType
    var content: String
    var position: CGPoint
    var size: CGSize
    var color: Color
}

enum CanvasElementType: String, Sendable {
    case stickyNote
    case shape
    case text
    case image
    case connector
}

struct DraggableCanvasElement: View {
    let element: CanvasElement
    let onMove: (String, CGPoint) -> Void
    @State private var dragOffset: CGSize = .zero
    @State private var isEditing = false

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            if isEditing {
                TextEditor(text: .constant(element.content))
                    .font(.body)
                    .scrollContentBackground(.hidden)
                    .background(.clear)
            } else {
                Text(element.content)
                    .font(.body)
                    .onTapGesture(count: 2) { isEditing = true }
            }
        }
        .padding(12)
        .frame(width: element.size.width, height: element.size.height, alignment: .topLeading)
        .background(element.color.opacity(0.3))
        .cornerRadius(8)
        .overlay(
            RoundedRectangle(cornerRadius: 8)
                .stroke(Color.secondary.opacity(0.2), lineWidth: 1)
        )
        .shadow(color: .black.opacity(0.1), radius: 4, x: 0, y: 2)
        .position(
            x: element.position.x + dragOffset.width,
            y: element.position.y + dragOffset.height
        )
        .gesture(
            DragGesture()
                .onChanged { value in
                    dragOffset = value.translation
                }
                .onEnded { value in
                    let newPos = CGPoint(
                        x: element.position.x + value.translation.width,
                        y: element.position.y + value.translation.height
                    )
                    dragOffset = .zero
                    onMove(element.id, newPos)
                }
        )
    }
}
